> [!WARNING]
> This README is a work in progress and is not complete yet. Some sections (configuration, Docker options) are still missing details and may change.

<div style="text-align: center">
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
  -p [port]:[port] \
  -p [rtc-port]:[rtc-port]/udp \
  -v ./config:[config path in container] \
  thedrewen/lagoon-concept
```

Then open `http://localhost:[port]` in your browser and log in with one of the accounts defined in your config file.

> [!TIP]
> To let friends join from outside your network, expose the ports above on your router or server and [set your public IP, e.g. via an environment variable].

### Run from source

**Prerequisites**

- [Rust](https://www.rust-lang.org/tools/install)
- [Node.js](https://nodejs.org/) and npm

**Back-end**

```bash
cd backend
cargo run
```

**Front-end**

```bash
cd frontend
npm install
npm start
```

Then open `http://localhost:4200` in your browser.

## ⚙️ Configuration

There is no sign-up page: **the host creates the accounts** in a config file, and users simply log in.

```[format, e.g. toml / yaml / json]
[example]
```

| Field | Description |
|---|---|
| `[username]` | The name used to log in |
| `[password]` | The account's password [specify whether it is stored hashed] |

To add or remove a user, edit the file and restart Lagoon. [adjust if accounts are reloaded live]

## 🤝 Contributing

Contributing couldn't be easier:

1. Create a branch
2. Develop or add your feature
3. Open a pull request

I'll review it and do whatever it takes to integrate it.

Please write your contribution **without AI, or with as little AI as possible**. This is a project made by hand, for fun.

## 📜 License

This project is licensed under the [MIT License](LICENSE).
