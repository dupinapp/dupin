# Worktrees

Type `wt dupin` to list checkouts or `wt owner/dupin fix/login` to narrow them by checked-out branch or path. The first word matches part of the last two segments of a ghq path, the owner and repository; a word with more slashes, such as `gitlab.com/owner/repo`, is matched against that many. Every further word must appear in the checkout's branch or path, in any order. Narrow to four repositories or fewer. Up to 50 checkouts appear, including detached ones. Unchecked-out branches are outside this search.

In Settings → Extensions choose ghq for **repositories**. Nothing is cached: every keystroke after `wt ` runs `ghq list -p` again, and reads the Git worktree metadata of up to four matching repositories with NUL delimiters, so results take as long as those commands do. Use trusted ghq roots with one path per line. No status, checkout, hooks, filters or remote lookup are needed. A truncated Git response, a bare entry or a prunable checkout produces no row.

Return opens the displayed folder in VS Code. Command-Return opens Terminal. Both use fixed bundle identifiers and directory arguments with a trailing slash. Only open trusted folders, as the receiving app can load project settings. Command-K also offers copying the path or branch.

Run `dupin ext check examples/extensions/worktree` and `dupin ext test examples/extensions/worktree`.

## GitHub links

**Find GitHub Worktrees** appears on a URL row only once you add it to `config.jsonc`:

```jsonc
{
	"advanced": {
		"kinds": {
			"url": {
				"actions": [{ "title": "Find GitHub Worktrees", "extension": "worktree/github" }],
			},
		},
	},
}
```

Choose it and confirm to share that URL with the extension, which also needs your permission to read URL rows. Rows from other extensions never offer it ([Kind actions](../../../docs/features/advanced.md#kind-actions)). Any HTTPS github.com link to a repository or something in it, such as `/pull/12/files` or an issue comment's `#issuecomment-1`, enters `wt`. You can also paste the URL after `wt`. No network request is made. The resulting query matches a ghq path ending in the exact host, owner and repository. Append a branch name to filter the linked checkouts, including those outside ghq.
