// Package rustworker talks to the mailing-worker binary over a length-prefixed
// JSON protocol. See crates/mailing-worker/PROTOCOL.md.
package rustworker

import "encoding/json"

const MaxFrame = 32 * 1024 * 1024

type Op string

const (
	OpPing   Op = "ping"
	OpRender Op = "render"
	OpSend   Op = "send"
)

type Request struct {
	ID       string       `json:"id"`
	Op       Op           `json:"op"`
	DryRun   bool         `json:"dry_run,omitempty"`
	SMTP     *SMTPConfig  `json:"smtp,omitempty"`
	Messages []MessageJob `json:"messages,omitempty"`
}

type SMTPConfig struct {
	Host          string `json:"host"`
	Port          uint16 `json:"port"`
	Username      string `json:"username,omitempty"`
	Password      string `json:"password,omitempty"`
	TLS           string `json:"tls,omitempty"` // none | starttls | tls
	HelloHostname string `json:"hello_hostname,omitempty"`
}

type MessageJob struct {
	SubscriberID int64             `json:"subscriber_id"`
	Engine       string            `json:"engine,omitempty"` // pre_rendered | minijinja
	From         string            `json:"from"`
	To           string            `json:"to"`
	Subject      string            `json:"subject,omitempty"`
	Body         string            `json:"body,omitempty"`
	AltBody      string            `json:"alt_body,omitempty"`
	ContentType  string            `json:"content_type,omitempty"`
	Headers      map[string]string `json:"headers,omitempty"`
	SubjectTpl   string            `json:"subject_tpl,omitempty"`
	BodyTpl      string            `json:"body_tpl,omitempty"`
	AltBodyTpl   string            `json:"alt_body_tpl,omitempty"`
	Context      json.RawMessage   `json:"context,omitempty"`
	Track        *TrackConfig      `json:"track,omitempty"`
}

type TrackConfig struct {
	Disable         bool   `json:"disable,omitempty"`
	ViewURL         string `json:"view_url,omitempty"`
	RootURL         string `json:"root_url,omitempty"`
	LinkTrackPrefix string `json:"link_track_prefix,omitempty"`
	UnsubURL        string `json:"unsub_url,omitempty"`
}

type Response struct {
	ID      string          `json:"id"`
	OK      bool            `json:"ok"`
	Error   *string         `json:"error"`
	Results []MessageResult `json:"results"`
}

type MessageResult struct {
	SubscriberID int64   `json:"subscriber_id"`
	OK           bool    `json:"ok"`
	Subject      *string `json:"subject"`
	Body         *string `json:"body"`
	Error        *string `json:"error"`
}
