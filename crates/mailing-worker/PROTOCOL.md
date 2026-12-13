# mailing-worker protocol

Length-prefixed JSON over TCP (default `127.0.0.1:9070`) or Unix domain socket.

## Framing

```
[u32 big-endian body length][UTF-8 JSON body]
```

Max body size: 32 MiB.

## Request

| Field | Type | Description |
| --- | --- | --- |
| `id` | string | Correlation id |
| `op` | string | `ping`, `render`, or `send` |
| `dry_run` | bool | If true, `send` skips SMTP and only builds MIME |
| `smtp` | object? | Required for `send` unless `dry_run` |
| `messages` | array | Message jobs (required for `render` / `send`) |

### Message job

Pre-rendered (Go html/template path):

```json
{
  "subscriber_id": 1,
  "engine": "pre_rendered",
  "from": "news@example.com",
  "to": "user@example.com",
  "subject": "Hello",
  "body": "<p>Hi</p>",
  "alt_body": "Hi",
  "content_type": "html",
  "headers": { "List-Unsubscribe": "<https://...>" }
}
```

Minijinja render:

```json
{
  "subscriber_id": 1,
  "engine": "minijinja",
  "from": "news@example.com",
  "to": "user@example.com",
  "subject_tpl": "Hi {{ Subscriber.name }}",
  "body_tpl": "<p>{{ TrackView() }} Hello {{ Subscriber.email }}</p>",
  "content_type": "html",
  "context": {
    "Subscriber": { "uuid": "...", "email": "...", "name": "...", "attribs": {} },
    "Campaign": { "uuid": "...", "name": "..." },
    "unsub_url": "https://..."
  },
  "track": {
    "disable": false,
    "view_url": "https://example.com/campaign/xxx/user/yyy",
    "root_url": "https://example.com",
    "link_track_prefix": "https://example.com/link/"
  }
}
```

Minijinja helpers: `TrackView()`, `TrackLink(url)`, `UnsubscribeURL()`, `RootURL()`, `Date(layout?)`.

## Response

```json
{
  "id": "...",
  "ok": true,
  "results": [
    {
      "subscriber_id": 1,
      "ok": true,
      "subject": "Hello",
      "body": "<p>Hi</p>",
      "error": null
    }
  ],
  "error": null
}
```
