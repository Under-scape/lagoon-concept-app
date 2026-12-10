<div align="center">
<img src="/assets/lagoon.png">
<h1>Lagoon</h1>
</div>

A simple, self-hosted chat room for hanging out with friends, with voice, video and screen sharing. A little nostalgia included. 🌊

Lagoon is a front-end and back-end application with **one single room** and real-time audio and video streaming, in the spirit of the good old days of group chats.

> [!NOTE]
> Lagoon is a nostalgic side project, not necessarily meant for the general public. It is shared as is, for fun, and may have rough edges or breaking changes.

## ✨ Features

- 🎧 Voice chat
- 📹 Video streaming
- 🖥️ Screen sharing
- 🏠 One single room, hosted by you
- 🔐 Login only: accounts are defined by the host in a config file, there is no public registration
- 🧩 Lua plugins, see [server/plugins](./server/plugins/README.md)
- 🐳 One-click launch with Docker
- 🪶 Static front-end, lightweight Rust back-end

## 🛠️ Tech stack

| Part | Technology |
|---|---|
| Backend | Rust, [mediasoup](https://mediasoup.org/) (WebRTC) and [warp](https://github.com/seanmonstar/warp) |
| Frontend | Angular (static build) with SCSS |

## 🚀 Getting started

### Quick start with Docker (recommended)

```bash
docker run -d \
  --name lagoon \
  -p 3030:3030 \
  -p 4000:4000/udp \
  -p 4000:4000 \
  -e SERVER_PUBLIC_IP=<your public IP> \
  -e HASH_SALT=<random string, 32+ characters> \
  -v ./config.yaml:/app/config.yaml \
  -v ./plugins:/app/plugins \
  thedrewen/lagoon
```

Then open `http://localhost:3030` in your browser and log in with one of the accounts defined in your config file.

> [!TIP]
> To let friends join from outside your network, expose the ports above on your router or server and set `SERVER_PUBLIC_IP` to your public IP.

> [!WARNING]
> Plugins can use `io` and `os` (including `os.execute`) and run with the permissions of the server process. Only install plugins you trust. The image runs as a non-root user; you can harden the container further by adding `--cap-drop ALL --security-opt no-new-privileges --memory 1g --cpus 2` to the `docker run` command, and never mount the Docker socket.

### Run from source

**Prerequisites**

- [Rust](https://www.rust-lang.org/tools/install)
- [Node.js](https://nodejs.org/) and npm

**Back-end**

```bash
cd server
cp .env.example .env   # then edit it
cargo run
```

The back-end serves the API, the WebSocket (`/ws`) and the files in `server/static`.

**Front-end**

```bash
cd frontend
npm install
npm start
```

Then open `http://localhost:4200` in your browser.

## ⚙️ Configuration

### Environment variables

Set them in a `.env` file (see `server/.env.example`) or in the container environment.

| Variable | Description | Default |
|---|---|---|
| `SERVER_PUBLIC_IP` | Public IP announced to WebRTC clients (**required**) | none |
| `HASH_SALT` | Secret used to sign login tokens, at least 32 characters (**required**, e.g. `openssl rand -hex 16`) | none |
| `API_PORT` | HTTP port (API, WebSocket and front-end) | `3030` |
| `WEBRTC_PORT` | WebRTC media port | `4000` |
| `CHANNEL_NAME` | Name of the room | `Lagoon Channel` |
| `PROTOCOL_MODE` | WebRTC transport protocol | `udp` |
| `MAX_CONNECTED` | Maximum number of connected users | none |

### Users

There is no sign-up page: **the host creates the accounts** in a `config.yaml` file, and users simply log in.

```yaml
users:
  # id
  admin:
    # Display Name
    display_name: Admin
    # https://bcrypt-generator.com/ (pwd: admin)
    hash_password: $2a$12$9i5KWCi95hlvNXqSsjt.x.2ryR.zfbb7wRW7eonDBpp15WuWVjiEa
    # User avatar
    avatar: /assets/lagoon.png
    # Admin
    is_admin: true
```

Each user is declared as a key under `users` (e.g. `admin` above), which is the identifier used to log in.

| Field | Description |
|---|---|
| `display_name` | The name shown to other users in the room |
| `hash_password` | The account's password, hashed with bcrypt (e.g. via [bcrypt-generator.com](https://bcrypt-generator.com/)) |
| `avatar` | Path to the user's avatar image |
| `is_admin` | Whether the user has admin privileges |

To add or remove a user, edit the file and restart Lagoon.

## 🔄 How it works

### First visit (not logged in)

1. The user lands on `/login` and submits their credentials.
2. The front-end calls `POST /api/login`, which returns a JWT valid for 24 hours.
3. The front-end stores the token, sends it in the `X-JWT` header on later requests, and the user is redirected to `/`, which then loads as described in [Returning visit](#returning-visit-already-logged-in).

```mermaid
sequenceDiagram
    actor User
    participant Front as Front-end
    participant Server

    User->>Front: Opens /login and submits credentials
    Front->>Server: POST /api/login
    Server-->>Front: JWT
    Front->>Front: Redirect to /
```

### Returning visit (already logged in)

**Opening `/login`:** the front-end checks the token with `GET /api/users/me`, which also returns the user's information (name, avatar), and automatically redirects to `/`.

**Opening `/`:**

1. The front-end calls `GET /api/users/me` to check the token and get the user's information.
2. It calls `/api/channel` to get the room information.
3. It displays the room.
4. The user clicks **Join**, which opens the WebSocket connection (`/ws`).

```mermaid
sequenceDiagram
    actor User
    participant Front as Front-end
    participant Server

    User->>Front: Opens / (or /login, redirected to /)
    Front->>Server: GET /api/users/me
    Server-->>Front: User information (name, avatar)
    Front->>Server: /api/channel
    Server-->>Front: Room information
    Front-->>User: Displays the room
    User->>Front: Clicks Join
    Front->>Server: Opens WebSocket connection
```

### After joining

Once the WebSocket connection is open, it is used to:

- exchange room information in real time;
- exchange the information needed to set up the WebRTC connection (signaling).

Audio, video and screen sharing then go through the WebRTC connection with the server ([mediasoup](https://mediasoup.org/)), not through the WebSocket.

```mermaid
sequenceDiagram
    participant Front as Front-end
    participant Server

    Front->>Server: Opens WebSocket connection
    par Real-time updates
        Front-->Server: Room information (WebSocket)
    and WebRTC setup
        Front-->Server: Signaling (WebSocket)
    end
    Front-->Server: Audio, video, screen sharing (WebRTC)
```

## 🤖 Use of AI

AI was used mainly as a helper: to write documentation and annotations (such as the plugin docs and the type definitions), and for guidance when we really didn't know how to do something. It was not used to write the majority of the code, which is written by hand.

## 🤝 Contributing

Contributing couldn't be easier:

1. Create a branch
2. Develop or add your feature
3. Open a pull request

I'll review it and do whatever it takes to integrate it.

Please write your contribution **without AI, or with as little AI as possible**. This is a project made by hand, for fun.

## 👥 Creators

- [TheDreWen](https://github.com/thedrewen)
- [Zelflor](https://github.com/zelflor)

## 📜 License

This project is licensed under the [MIT License](LICENSE).

## 🙏 Acknowledgments

Some parts of this project were taken from [Inari](https://github.com/thedrewen/inari).
