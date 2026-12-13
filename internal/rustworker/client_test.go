package rustworker

import (
	"os"
	"strings"
	"testing"
	"time"
)

func TestWorkerIntegration(t *testing.T) {
	addr := os.Getenv("MAILING_WORKER_ADDR")
	if addr == "" {
		addr = "127.0.0.1:19070"
	}

	c := New(Config{Address: addr, Timeout: 5 * time.Second})
	if err := c.Ping(); err != nil {
		t.Skipf("mailing-worker not running at %s: %v", addr, err)
	}

	resp, err := c.Render([]MessageJob{{
		SubscriberID: 1,
		Engine:       "minijinja",
		From:         "news@example.com",
		To:           "ada@example.com",
		SubjectTpl:   "Hi {{ Subscriber.name }}",
		BodyTpl:      "{{ TrackView() }}{{ Subscriber.email }}",
		ContentType:  "html",
		Context:      []byte(`{"Subscriber":{"name":"Ada","email":"ada@example.com"},"Campaign":{"uuid":"c1"}}`),
		Track: &TrackConfig{
			ViewURL: "https://example.com/pixel",
			RootURL: "https://example.com",
		},
	}})
	if err != nil {
		t.Fatalf("render: %v", err)
	}
	if !resp.OK || len(resp.Results) != 1 || !resp.Results[0].OK {
		t.Fatalf("unexpected render response: %+v", resp)
	}
	if resp.Results[0].Subject == nil || *resp.Results[0].Subject != "Hi Ada" {
		t.Fatalf("subject = %v", resp.Results[0].Subject)
	}
	body := ""
	if resp.Results[0].Body != nil {
		body = *resp.Results[0].Body
	}
	if !strings.Contains(body, "ada@example.com") || !strings.Contains(body, "https://example.com/pixel") {
		t.Fatalf("body = %q", body)
	}

	sendResp, err := c.Send([]MessageJob{{
		SubscriberID: 2,
		Engine:       "pre_rendered",
		From:         "news@example.com",
		To:           "bob@example.com",
		Subject:      "Hello",
		Body:         "<p>Hi</p>",
		ContentType:  "html",
		Headers:      map[string]string{"X-Test": "1"},
	}}, nil, true)
	if err != nil {
		t.Fatalf("send dry_run: %v", err)
	}
	if !sendResp.OK || len(sendResp.Results) != 1 || !sendResp.Results[0].OK {
		t.Fatalf("unexpected send response: %+v", sendResp)
	}
}
