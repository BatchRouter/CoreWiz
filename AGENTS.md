# CoreWiz development

- Use Fleet to coordinate work spanning the workspace or its apps. Keep the active checklist current, give each worker a distinct write scope, and verify changes against the requested behavior.
- Read [the shared instructions](AI/instructions/README.md) and each affected project's own instructions before editing. The repositories under `projects/` have independent branches, local changes, and release histories. Commit changes in the owning repository.
- Start feature and fix branches from the current official `dev`. Open PRs into `dev` and promote reviewed changes by PR to `main`. Preserve in-flight work and verify the actual GitHub repository and upstream branch before changing remotes or refs.
- Use [the inventory](repositories.json) and `node scripts/bootstrap.mjs` for project checkouts. Release tags and deployment have separate project instructions.
