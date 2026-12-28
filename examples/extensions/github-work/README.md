# GitHub Work

Type `ghw` and a space to search your open review requests, your pull requests, with drafts and failing checks marked, and the open issues assigned to you. Issues that are not assigned to you are not in this list. <kbd>↩</kbd> opens a row on github.com; <kbd>⌘K</kbd> also offers **Copy link** and **Refresh from GitHub**.

## CI status

On a pull request, press <kbd>⌘↩</kbd> or choose **Show checks** to list its checks with their state: `fail`, `pending`, `cancel`, `pass` or `skipping`, in that order. <kbd>↩</kbd> opens a check that is on github.com, and the pull request for any other. Typing filters the list.

## Search a repository

Choose **Search a repository**, write `owner/name` and some words, and press <kbd>⌘↩</kbd>. The page lists up to 20 open issues and pull requests in that repository, by anyone, with those words in the title. Typing there filters what was found.

## Set it up

```sh
dupin ext install ./examples/extensions/github-work
```

Install the [GitHub CLI](https://cli.github.com) and sign in with `gh auth login`. Choose **Refresh from GitHub**, and allow each of the four refresh commands and the storage, picking your `gh` program for each command. Dupin asks for what is still missing, so you may need to choose **Refresh from GitHub** again; Settings → Extensions lists them all. **Show checks** and **Search a repository** have a command each, which you allow when you first use them.

## What it runs and keeps

- Every command is written out in [`package.json`](./package.json), and all of them only read.
- **Refresh from GitHub** runs four `gh search` commands: your review requests, your pull requests, those with failing checks and the open issues assigned to you. They take no input.
- **Show checks** runs `gh pr checks` once, with the link of the row you chose.
- **Search a repository** runs `gh search issues` once when you submit, sending the repository and words you wrote to GitHub. The words can hold no `:`, so they cannot add a qualifier that searches elsewhere.
- No `gh` command runs as you type or on a timer, so opening and filtering the list never waits for the network.
- Dupin matches what you type against the saved rows. The extension never receives that query.
- `gh` uses its own sign-in. The extension never handles a token.
- Titles, links and states, private ones included, are saved in the extension's encrypted storage for up to seven days. Each refresh replaces them and starts the seven days again. Dupin re-reads them every hour, so an open list drops expired rows.
- Checks and repository search results are not saved.
- Only links on github.com are opened, and a repository search keeps only links in that repository.

## Limits

- Each list holds the 30 most recently updated items, and archived repositories are left out.
- The saved list marks only failing checks. Use **Show checks** for the rest. Review decisions are not shown.
- The checks page lists 30 checks; a last row opens the rest on GitHub.
- A failing pull request is marked only when it is also among your 30 most recently updated ones.
- Rows are as old as the last refresh, which the first row shows.
- GitHub Enterprise hosts are not supported.
- `gh` gets only `HOME` and a few other variables from Dupin, so a configuration kept elsewhere with `GH_CONFIG_DIR` or `XDG_CONFIG_HOME` is not found.
- Several words are searched as one phrase.
- If any of the four refresh commands fails, the saved rows stay as they are.
