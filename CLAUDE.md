# Lagoon

## Working rules

### Git

- `develop` is the main development branch; `main` is for production only.
- One task at a time, on a dedicated branch created from `develop` (`feat/<topic>`, `fix/<topic>`, `chore/<topic>`). Never commit directly to `develop` or `main`.
- Once a task is validated: squash merge into `develop` (one commit per task), then delete the branch locally and on the remote.
- Commits follow Conventional Commits.

### Process

- Develop the task with tests on its branch, then apply the user's feedback on the same branch.
- Never merge or delete the branch before explicit validation from the user.

### Release

- Fast-forward `develop` into `main` (`git merge --ff-only develop`), then tag that `main` commit `vX.Y.Z` (strict semver). A tag never points to `develop`.
- Update `package.json` and `package-lock.json` to match the tag.
- Never push, tag or merge without an explicit request.

### Quality

- Add tests with new code and run the project checks before considering a task done.
- Readable code: small functions, explicit names; comment the "why".
- Validate all user input on the server side. No unnecessary dependency.

### Behavior

- Push back on risky or inconsistent requests and propose an alternative.
- For visual work, no complex setup (headless browsers, system libs): ask for a screenshot or a validation.
- Keep `PLAN.md` up to date.

### Language

- Everything in the repository is in English. End-user text is localized (i18n). Converse in the user's language.

## Project

- `frontend/`: Angular 22 app. `npm run build`, `npm test` (Vitest).
- `server/`: backend.
- Desktop and mobile room views live in `frontend/src/app/components/room/{desktop,mobile}`.
