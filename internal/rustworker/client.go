package rustworker

import (
	"encoding/binary"
	"encoding/json"
	"fmt"
	"io"
	"net"
	"strings"
	"sync"
	"time"

	"github.com/google/uuid"
)

// Config configures the worker client.
type Config struct {
	// Address is host:port or unix:/path/to.sock
	Address string
	Timeout time.Duration
}

// Client is a thread-safe mailing-worker client.
type Client struct {
	cfg Config
	mu  sync.Mutex
}

// New returns a client. It does not dial until the first request.
func New(cfg Config) *Client {
	if cfg.Timeout <= 0 {
		cfg.Timeout = 30 * time.Second
	}
	if cfg.Address == "" {
		cfg.Address = "127.0.0.1:9070"
	}
	return &Client{cfg: cfg}
}

// Ping checks worker liveness.
func (c *Client) Ping() error {
	resp, err := c.do(Request{ID: uuid.NewString(), Op: OpPing})
	if err != nil {
		return err
	}
	if !resp.OK {
		return fmt.Errorf("rust worker ping failed: %v", deref(resp.Error))
	}
	return nil
}

// Render asks the worker to render messages (minijinja or passthrough).
func (c *Client) Render(msgs []MessageJob) (*Response, error) {
	return c.do(Request{
		ID:       uuid.NewString(),
		Op:       OpRender,
		Messages: msgs,
	})
}

// Send asks the worker to render (if needed), build MIME, and send (or dry-run).
func (c *Client) Send(msgs []MessageJob, smtp *SMTPConfig, dryRun bool) (*Response, error) {
	return c.do(Request{
		ID:       uuid.NewString(),
		Op:       OpSend,
		DryRun:   dryRun,
		SMTP:     smtp,
		Messages: msgs,
	})
}

func (c *Client) do(req Request) (*Response, error) {
	c.mu.Lock()
	defer c.mu.Unlock()

	conn, err := c.dial()
	if err != nil {
		return nil, err
	}
	defer conn.Close()

	_ = conn.SetDeadline(time.Now().Add(c.cfg.Timeout))

	body, err := json.Marshal(req)
	if err != nil {
		return nil, err
	}
	if len(body) > MaxFrame {
		return nil, fmt.Errorf("request too large: %d", len(body))
	}

	var lenBuf [4]byte
	binary.BigEndian.PutUint32(lenBuf[:], uint32(len(body)))
	if _, err := conn.Write(lenBuf[:]); err != nil {
		return nil, fmt.Errorf("write length: %w", err)
	}
	if _, err := conn.Write(body); err != nil {
		return nil, fmt.Errorf("write body: %w", err)
	}

	if _, err := io.ReadFull(conn, lenBuf[:]); err != nil {
		return nil, fmt.Errorf("read length: %w", err)
	}
	n := binary.BigEndian.Uint32(lenBuf[:])
	if n == 0 || n > MaxFrame {
		return nil, fmt.Errorf("invalid response length %d", n)
	}
	respBody := make([]byte, n)
	if _, err := io.ReadFull(conn, respBody); err != nil {
		return nil, fmt.Errorf("read body: %w", err)
	}

	var resp Response
	if err := json.Unmarshal(respBody, &resp); err != nil {
		return nil, fmt.Errorf("decode response: %w", err)
	}
	return &resp, nil
}

func (c *Client) dial() (net.Conn, error) {
	addr := c.cfg.Address
	if strings.HasPrefix(addr, "unix:") {
		path := strings.TrimPrefix(addr, "unix:")
		return net.DialTimeout("unix", path, c.cfg.Timeout)
	}
	return net.DialTimeout("tcp", addr, c.cfg.Timeout)
}

func deref(s *string) string {
	if s == nil {
		return ""
	}
	return *s
}
