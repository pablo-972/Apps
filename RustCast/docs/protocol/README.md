# Protocol

The tablet page and the server talk over HTTP and one WebSocket per tablet.
The page is built into the binary, so the tablet needs nothing installed.


## Link

```text
http://<address>:<port>/?t=<token>
```

| Part | Value |
| --- | --- |
| `address` | The address of the computer on the network, or `localhost` with the USB cable |
| `port` | `port` of the settings, `8765` by default |
| `token` | 12 random hexadecimal characters, from `/dev/urandom` |

Both endpoints check the token, and compare all of it every time, so the time
taken tells nothing about it. Without the right token they answer
`403 Forbidden`.

| Endpoint | Purpose |
| --- | --- |
| `GET /?t=<token>` | The tablet page |
| `GET /ws?t=<token>` | The WebSocket of the tablet |


## Messages from the Tablet

Text messages, as JSON with a short `t` tag, since there are many per second.
Coordinates go from 0 to 1, so they do not depend on the size of the page.

| `t` | Fields | Meaning |
| --- | --- | --- |
| `hello` | `w`, `h` | Size of the screen, in device pixels |
| `pm` | `x`, `y` | Pointer moved |
| `pb` | `b`, `p` | Button `b` (Linux code) pressed or released |
| `td` | `s`, `x`, `y` | Finger `s` down |
| `tm` | `s`, `x`, `y` | Finger `s` moved |
| `tu` | `s` | Finger `s` up |
| `wh` | `a`, `n` | `n` wheel steps on axis `a`: 0 vertical, 1 horizontal |

The text `a`, alone, means an image was drawn.

The values are kept in range before they reach GNOME: up to 10 fingers, only
the left, right and middle buttons, and up to 10 wheel steps per message.
Messages that cannot be read are ignored.


## Messages to the Tablet

The images go as binary messages, one JPEG each. The rest are JSON:

| `t` | Fields | Meaning |
| --- | --- | --- |
| `mode` | `w`, `h` | The display is on, with this size |
| `stopped` | `reason` | The display was removed, and why |
| `kicked` | | The tablet was disconnected from the window |

A tablet that gets `kicked` does not connect again by itself.


## Flow Control

At most two images are sent and not yet drawn. When the tablet is slow, the
images in between are skipped: it always gets the newest one, instead of a
queue that adds delay.

```mermaid
sequenceDiagram
    participant Page
    participant Server
    Page->>Server: hello (w, h)
    Server->>Page: mode (w, h)
    Server->>Page: JPEG
    Server->>Page: JPEG
    Page->>Server: a
    Server->>Page: JPEG (the newest)
    Page->>Server: td, tm, tu
```
