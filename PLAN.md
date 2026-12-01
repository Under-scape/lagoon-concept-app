# Plan

Remaining work for the flow described in `README.md` ("How it works").

## Server

- [ ] `/api/login`: check credentials against the host's config file, set the token cookie
- [ ] `/api/verify`: validate the token, return user information (name, avatar)
- [ ] `/api/channel`: return room information (requires a valid token)
- [ ] WebSocket endpoint used by **Join** (requires a valid token)
- [ ] Real-time room updates over the WebSocket
- [ ] WebRTC signaling over the WebSocket and media handling with mediasoup

## Front-end

- [ ] Login page: submit credentials, redirect to `/`; redirect there directly if already logged in
- [ ] Room page: verify the token, load and display room information, **Join** button
- [ ] Room page: open the WebSocket, apply real-time updates, set up the WebRTC connection
