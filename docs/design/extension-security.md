# Extension security

An extension that converts units can read the number you type. A weather extension can also send a location to a service. If the weather extension can read the clipboard too, the same request could carry a copied address. A list of three permissions tells you very little about that combination.

Dupin keeps JavaScript in a separate process and makes the app responsible for deciding what each call can do. Start with the [user-facing permission rules](../features/extension-permissions.md) or the [broker’s decision procedure](../capability-broker.md) for the current contract. The [case files](#case-files) explain what prompted these choices.

## Decisions to preserve

| Question                           | Dupin’s rule                                                                                                                                                             | What to check                                                                                                                                                                                                         |
| ---------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Can it see my first search?        | A new third-party package starts off. The app builds the activation row from the manifest. The first search goes to the guest only if the user turns it on.              | Check the prompt on [first use](../../scripts/e2e/sectioned-list.nu) and before [actions](../../scripts/e2e/action-helpers.nu). Check the [execution gate](../../crates/dupin/src/extensions/provider.rs) separately. |
| Who supplied this code?            | A revision binds the manifest and modules to a source identity and the sandbox policy. For bundled and managed installs the app verifies the bytes sent for compilation. | [Change the commit of a local Git source without changing the files](../../scripts/e2e/extension-consent.nu). The next query needs a fresh decision.                                                                  |
| Where could my data go?            | For each HTTP origin, Settings explains which inputs the extension can obtain and when it can send them. Even a GET request can carry text in its URL.                   | [Review a synthetic destination](../../scripts/e2e/extension-consent.nu) without granting network access. Review both sides when an extension also reads local data.                                                  |
| Can it discover another extension? | Keep package directories, grants and storage out of the files API. Exchange selected fields through the host.                                                            | [Share a parent folder](../../scripts/e2e/extension-privacy.nu). An ordinary file remains visible. Dupin’s folder stays hidden.                                                                                       |
| Can I stop just this release?      | A local block follows a package ID and content digest across reinstall. A new source or policy cannot lift it. Unblocking leaves the package off.                        | [Block, remove, reinstall and recover](../../crates/dupin-broker/src/tests/broker.rs). [Reopen the encrypted store](../../crates/dupin/src/extensions/grants.rs), including when a record is damaged.                 |

## Who is trusted?

Treat package contents, names, metadata, remote replies and proposed actions as untrusted input. The app owns the identity of each call, the user action that triggered it, the permission prompt and the final effect. Trust the installed app, the operating system, the user’s own configuration and the people who can edit those files. File grants and the local block list cannot defend against an administrator or a program already running with the user’s full access.

### Runtime and host

Use [QuickJS-ng in a confined helper](./extension-platform.md#decision-summary). The app may compile a package for diagnostics before activation in a separate compile process. Compilation never evaluates its module. Bundled packages can share a resident execution host. Each third-party package has a dedicated execution host. A fresh engine for each call, resource limits and a watchdog limit what a slow or broken guest can disrupt. The helper’s macOS sandbox denies direct file, process and network access. On other platforms the helper refuses to compile or run extensions. Treat an engine fault and a host call with the wrong permissions as separate risks.

Keep native providers in the trusted application. Loading an arbitrary native library into Dupin would give that library the app’s process and permissions. A future native extension would need an independently confined process, an audited host protocol and a way to terminate and revoke access. Measure startup, memory, cancellation and recovery before adding another runtime.

The app checks every request against the declaration, current grant, binding, trigger and operating system access. Check the permit again before using the result or performing an effect. A new clipboard watch cannot receive a copy made before it subscribed. The separate clipboard read permission can expose the current contents on a user action, even if the copy predates the grant. Revocation invalidates pending work and old results. It cannot recall a completed action or a request that already reached a server.

### Three different identities

- **Package ID** selects a package’s namespace. Running `dupin ext remove` clears local grants and activation for that name. If a folder disappears during a scan, Dupin unloads it and retains the saved decisions.
- **Content digest** identifies the manifest and modules. Blocking uses this digest under the package ID. Changing only a tag or a source reference leaves those bytes blocked. Editing the manifest alone produces a new build. The installed list has a separate integrity check covering each file’s path, executable bit and bytes.
- **Approval revision** also includes the source and sandbox policy. A change of context requires fresh activation and local grants. Explicit denials survive. Saved data belongs to the package ID, so allowing storage again lets the new code read it. Dupin says so when there is any. Deleting it clears this Mac only, and allowing sync brings back what other Macs hold. Within one context, changes to code still require renewed approval for commands, scripts, HTTP, local data available alongside HTTP and any broader scope. Unchanged lower-risk grants can carry over.

A GitHub repository ID and owner ID help detect a transfer or replacement. They cannot prove who wrote a commit, who controls the account today or whether the code is safe. For a `github:` install with both IDs, a new commit with identical package bytes under the same owner and repository keeps its approval context. Other Git sources bind approval to the source and resolved commit. Folder installs rely on control of the path. A loose development folder has no installed file list to verify against. See [what installation verifies](../features/extension-distribution.md#the-installed-extensions-list).

### Combining permissions

A guest can put a keyword search, submitted form value or preference into a request without asking for a separate permission for that input. HTTP GET and HEAD can run during search or a background event, including a clipboard change while the panel is closed. Other HTTP methods need an action. An origin grant limits the recipient but cannot establish what the recipient will retain. A permitted command or script runs with the user’s own access and may reach data and services outside the guest sandbox.

For cross-extension features, keep routing in Dupin. A [handoff](../features/advanced.md#passing-a-result-to-another-extension) exists only where the user's configuration names both packages, asks every time, and carries one field. It is bound to the source as it was when the row was listed and to the recipient as it was when the user chose the action. [Filters and actions](../features/extension-permissions.md#rows-and-query) receive only the fields allowed for a row kind and require separate access to query text. A row does not transfer the producing package’s permissions. Avoid an inventory API, shared writable directories and generic calls that borrow another package’s authority. The files API hides private paths from listings and direct reads, including through a shared parent. It cannot eliminate every inference from visible results, timing or data the user chose to share.

### Recovery

[Block the installed build](../features/extension-distribution.md#blocking-a-build-on-this-mac) while you investigate. If the problem could affect multiple builds, turn the extension off or remove it. Review saved data separately. Revoke credentials with the affected service if the extension may have received them. Install a known good build and review what it requests.

A block is local to this Mac. There is no remote revocation feed or central record of which machines ran a build. If a grant record cannot be authenticated, Dupin preserves it and withholds all extension grants, including bundled ones. A failed write leaves the previous decision in force. See [encrypted storage](../features/storage.md#built-in-namespaces).

### What the proofs cover

The [Verus checks](../development.md#extension-permissions-and-system-commands) run against the broker’s Rust decisions. A change of approval context drops the old local grant. A grant awaiting review cannot satisfy the new declaration. A blocked build stays off even if the configuration enables it, and lifting the block leaves an explicit off choice. The first refusal of a pending macOS permission request invalidates waiting work. Repeating the refusal leaves the generation unchanged.

These proofs take the identity comparisons, scope coverage, review requirement, block status and macOS reports as inputs. Tests still need to check how Dupin derives those inputs, saves the decision and stops the affected work. For example, the proof starts with whether the approval context changed. The source update test above checks that changing the Git commit of a local source actually changes that context.

## Reviewing the next change

1. Identify the earliest point at which the guest sees data. Try first use, explicit off, reload, restart and a stale result from before an update.
2. Trace the same operation from a keyword, filter, action and background event. Check the owner and trigger at the last point where the host can still stop the effect.
3. Pair each new source of data with every available output, including a URL, program argument or saved record. Read the actual consent screen for that combination.
4. Exercise a damaged grant, a failed save and recovery with the network unavailable. Check that an unaffected extension and ordinary launcher commands still work when a single build is blocked.

## Case files

The 25 records below comprise 11 reported incidents, ten advisories, two investigations, one regulatory order and one platform response. The labels describe the evidence. An advisory establishes a disclosed failure mode, without an assumption of in-the-wild exploitation. The lessons include possible future safeguards. The sections above describe what Dupin implements today. This is a deliberately selected set, so the counts say nothing about the prevalence of a problem.

### Who can change a trusted package?

#### 01 · Nano Adblocker and Nano Defender · Chromium · October 2020

**Incident.** The original maintainer announced a handover and relinquished the store listings. Reporting then documented malicious updates and data uploads from the Chromium builds. This account concerns that distribution channel. [Maintainer’s handover](https://github.com/NanoAdblocker/NanoCore/issues/362) · [Contemporary investigation](https://arstechnica.com/information-technology/2020/10/popular-chromium-ad-blockers-caught-stealing-user-data-and-accessing-accounts/)

**Lesson for Dupin.** Treat a change of stewardship as a user decision. Show the resolved source and the exact installed revision. A stable display name gives no assurance about who controls the next update.

#### 02 · Chrometana · Chrome · June 2017

**Incident.** The author reported that someone else had published a release containing malware without permission, then shipped a clean update. The author said two-factor authentication was already on. The Web Store team acknowledged a campaign targeting publishers. The precise path into this account is uncertain. [Author and Chrome Web Store team](https://groups.google.com/a/chromium.org/g/chromium-extensions/c/oJN2JJknXZo)

**Lesson for Dupin.** Handle a bad release from a familiar publisher. Keep an independent means of quarantining a specific build, and identify which machines actually ran it.

#### 03 · WordPress.org · June 2024

**Incident.** Five compromised contributor accounts issued malicious updates to five plugins. The plugins team shipped security updates. WordPress.org subsequently announced mandatory two-factor authentication for plugin and theme authors and separate SVN passwords. [Plugins team incident notice](https://make.wordpress.org/plugins/2024/06/26/keeping-your-plugin-committer-accounts-secure/) · [Publishing changes](https://make.wordpress.org/plugins/2024/09/04/upcoming-security-changes-for-plugin-and-theme-authors-on-wordpress-org/)

**Lesson for Dupin.** Separate publishing credentials from day-to-day accounts and scope them to one package. Keep the approval decision on the receiving device even when the publisher has authenticated.

#### 04 · Open VSX · October 2025

**Incident.** Eclipse confirmed leaked publishing tokens and removed malicious extensions. It distinguished developer-side leaks from a registry breach, disputed claims of autonomous propagation and cautioned that automated downloads inflated counts. [Eclipse response](https://blogs.eclipse.org/post/mika%C3%ABl-barbero/open-vsx-security-update-october-2025)

**Lesson for Dupin.** Give each release job narrowly scoped, revocable credentials. Measure downloads, activation and use of sensitive capabilities separately when assessing impact. Avoid collecting users’ extension lists.

#### 05 · Open VSX automated publication · May–July 2025

**Advisory.** Builds for a curated publication service could have reached a credential able to publish across namespaces. Eclipse separated builds, rotated the credential and proactively disabled 81 extensions. Its audit found no evidence of compromise. This was separate from October’s campaign. [Eclipse advisory and audit](https://blogs.eclipse.org/post/mika%C3%ABl-barbero/eclipse-open-vsx-registry-security-advisory)

**Lesson for Dupin.** If Dupin builds packages, isolate each build from signing and publishing. Publish only the immutable output approved by a separate step. Preserve install without build hooks.

#### 06 · event-stream and Copay · npm · 2018

**Incident.** A new maintainer introduced a dependency that changed the output of a particular downstream build. npm confirmed the modified code shipped in Copay releases. The outcome depended on the build environment. [npm incident analysis](https://blog.npmjs.org/post/180565383195/details-about-the-event-stream-incident.html)

**Lesson for Dupin.** Include all executable modules in the approval identity. For a bundle, review the actual distributed output and retain build provenance. A clean source review alone cannot attest to that output.

#### 07 · tj-actions/changed-files · GitHub Actions · March 2025

**Incident.** Several existing version tags were redirected to a malicious commit. Workflow logs could expose secrets during the affected period. The advisory does not establish that every consumer leaked a secret. [GitHub advisory](https://github.com/advisories/GHSA-mrrh-fwg8-r2c3)

**Lesson for Dupin.** Resolve mutable references once. Show and persist the immutable commit and content digest. Sync must reproduce those bytes or stop. Never let a fresh resolution masquerade as a restore.

#### 08 · Minecraft mods · CurseForge · June 2023

**Incident.** An infected creator device enabled impersonation and the publication of infected files in popular projects. The platform already scanned uploads. It removed affected files and refined scanning and moderation. [CurseForge incident report](https://blog.curseforge.com/safeguarding-our-community-curseforge-fighting-malware-incident-report/)

**Lesson for Dupin.** Keep guest code away from other packages and publisher credentials. Include a recovery procedure for already installed files. A successful scan is one signal in a layered design.

### What can a normal feature reveal or change?

#### 09 · JetBrains Marketplace AI plugins · June 2026

**Incident.** JetBrains reported 15 plugins across seven publisher accounts built to collect provider API keys entered by users. It removed the plugins, banned the accounts and marked affected versions broken for the next IDE launch. Its existing verifier focused on compatibility and API use. [JetBrains incident report](https://blog.jetbrains.com/platform/2026/06/marketplace-ecosystem-security-update-malicious-ai-plugins/)

**Lesson for Dupin.** Keep credentials in host-owned UI and storage. Offer a constrained operation for the intended service. Ordinary guest text fields cannot protect a secret the user gives directly to that guest. Tell affected users when to rotate credentials.

#### 10 · Web of Trust · November 2016

**Investigation.** NDR traced browsing histories through intermediaries. The vendor described the data as anonymous. Reporters say they identified more than 50 people from the sample. This is a journalistic investigation. [NDR investigation, in German](https://www.ndr.de/der_ndr/presse/mitteilungen/Millionen-Deutsche-im-Netz-ausgespaeht-Spionage-per-Add-on,pressemeldungndr17814.html)

**Lesson for Dupin.** Treat document names, URLs and query histories as potentially identifying. Aggregate diagnostics locally and exclude text, paths, destinations containing user content and stable per-user traces.

#### 11 · DataSpii · Chrome and Firefox · July 2019

**Investigation.** A researcher traced browsing activity collected by eight extensions to a data service. In one reported test, collection continued after a remote disable and stopped on removal. That observation applies to the tested setup. [Original investigation, especially §1.4](https://securitywithsam.com/2019/07/dataspii-leak-via-browser-extensions/)

**Lesson for Dupin.** Make deactivation observable at the host. Close subscriptions, invalidate outstanding work and prevent fresh effects. Preserve a separate option to erase stored data. Prior transmissions cannot be recalled.

#### 12 · Avast · browser extensions and antivirus · June 2024

**Regulatory order.** The US FTC issued a final order over allegations of collecting and selling browsing information without adequate notice or consent. The case included both extensions and antivirus software. The order restricted advertising uses and required other remedies. [FTC final order announcement](https://www.ftc.gov/news-events/news/press-releases/2024/06/ftc-finalizes-order-avast-banning-it-selling-or-licensing-web-browsing-data-advertising-requiring-it)

**Lesson for Dupin.** Present the data category and destination together. Explain that once a service receives data, the local broker cannot guarantee retention, resale or the stated purpose. Send only what the service needs.

#### 13 · Chrome inline installation · 2015–2018

**Platform response.** Google identified deceptive sites and advertisements as a source of unintended installs. It first disabled inline installation for affected extensions, then phased out the mechanism and directed users through the store. [Chromium on deceptive installs](https://blog.chromium.org/2015/08/protecting-users-from-deceptive-inline.html) · [Chrome migration timetable](https://developer.chrome.com/docs/extensions/mv2/inline-faq)

**Lesson for Dupin.** Use a consistent host-owned review screen. Keep extension text visually distinct from permission controls. A return key intended to choose a result must never grant a newly arrived high-risk prompt.

#### 14 · KDE Plasma global theme · March 2024

**Incident.** KDE reported personal data loss after a theme ran faulty code. A Plasma developer attributed the incident to a scripting mistake. The word ‘theme’ had concealed how much code a theme could run. [KDE warning](https://discuss.kde.org/t/warning-global-themes-and-widgets-created-by-3rd-party-developers-for-plasma-can-and-will-run-arbitrary-code-you-are-encouraged-to-exercise-extreme-caution-when-using-these-products/12714) · [Developer account](https://blog.davidedmundson.co.uk/blog/2024/03/)

**Lesson for Dupin.** Classify packages by what can execute. Keep data-only formats narrowly parsed and show what can run. Put the same restrictions on accidental mistakes as on hostile code.

### Where does the boundary move?

#### 15 · Figma plugins · September–October 2019

**Advisory.** Figma disclosed isolation defects in its Realms shim. It suspended publication, audited plugins and switched to QuickJS compiled to WebAssembly. Figma found no evidence that a published plugin had exploited the defects. [Figma engineering report](https://www.figma.com/blog/an-update-on-plugin-security/)

**Lesson for Dupin.** Use independent enforcement layers. Retain the macOS process boundary around QuickJS-ng, validate every host operation and know how to pause distribution. Figma’s VM inside WebAssembly and Dupin’s native helper have different containment properties.

#### 16 · Jenkins scripting plugins · April 2017

**Advisory.** Jenkins identified multiple plugins whose scripting features could allow lower-privileged users to run code in the controller. Fixes included sandboxing and administrator approval. Jenkins also documents that whole-script approval is shared across integrations. [Jenkins advisory](https://www.jenkins.io/security/advisory/2017-04-10/) · [Approval scope](https://www.jenkins.io/doc/book/managing/script-approval/)

**Lesson for Dupin.** Bind an approval to its package, intended action, inputs and authority. Approval of identical code in one context must not silently grant permission to another package.

#### 17 · Home Assistant custom integrations · January 2021

**Advisory.** Several independently maintained integrations exposed local files without authentication. Home Assistant added protection in Core and maintainers supplied separate fixes. A subsequent change introduced versions to support blocking insecure releases. [Home Assistant disclosure](https://www.home-assistant.io/blog/2021/01/22/security-disclosure/) · [Integration version policy](https://contributors.home-assistant.io/blog/2021/01/29/custom-integration-changes/)

**Lesson for Dupin.** Put file access and resource serving behind shared, scoped host services. Make a single host fix effective for all packages, and allow targeted withdrawal of affected versions.

#### 18 · Tauri child frames · May 2024

**Advisory.** Tauri documented that some remote frames could access the parent window’s IPC surface without the intended origin approval. Fixes restricted injection and added checks to the IPC layer. The advisory specifies prerequisites and platform differences. [Tauri advisory on frame identity](https://github.com/tauri-apps/tauri/security/advisories/GHSA-57fm-592m-34r7)

**Lesson for Dupin.** Derive the principal from the trusted connection and its execution context. A child view, preview or nested action needs explicit, bounded authority. Treat a guest-supplied origin as a claim that needs independent verification.

#### 19 · Tauri channel responses · September 2026

**Advisory.** Responses queued for one webview could be retrieved or consumed by another. The fix bound responses to the owning webview, restricted retrieval and changed identifier handling. [Tauri advisory on response ownership](https://github.com/tauri-apps/tauri/security/advisories/GHSA-w28w-mhc8-qvjv)

**Lesson for Dupin.** Check ownership when data is returned as well as when requested. Apply this to pending replies, file and image handles, cached results, pagination and subscriptions. Resolve opaque identifiers against the owner.

#### 20 · VS Code remote workspace trust · November 2026

**Advisory.** A network-backed workspace configuration could be classified as trusted and launch processes before the user made a trust decision. VS Code 1.145.3 applied the normal decision to these workspace resources. [Microsoft workspace advisory](https://github.com/microsoft/vscode/security/advisories/GHSA-g3fj-wc2g-v3j5) · [Limits of Workspace Trust](https://code.visualstudio.com/docs/editing/workspaces/workspace-trust)

**Lesson for Dupin.** Use one activation policy across keyword search, startup, default results, background events, deep links and restoration. Define what a disabled package may run before adding a new entry point.

#### 21 · VS Code built-in GitHub credential provider · June 2026

**Advisory.** A credential decision during a repository operation accepted a broader set of destinations than intended. This path occurred before workspace trust. Microsoft tightened host matching in 1.123.1. It required a user-initiated operation. [Microsoft credential-provider advisory](https://github.com/microsoft/vscode/security/advisories/GHSA-qcxw-jfff-cxpc)

**Lesson for Dupin.** Bind credentials to the precise intended destination and operation, including redirects and indirect requests. Keep discovery, download and helper setup inside the threat model.

#### 22 · Electron child windows · February 2019

**Advisory.** A BrowserView could create a child with Node integration enabled despite the parent’s configured restriction. Electron published a fix. This concerned a specific historical configuration. [Electron fix notice](https://www.electronjs.org/blog/window-open-fix)

**Lesson for Dupin.** Test inherited privileges for every new execution context. Include the compiler, preview, cold helper, restarted helper and any future native bridge.

#### 23 · Jenkins JUnit plugin · November 2022

**Advisory.** Automatic conversion of test-report URLs into clickable links introduced an unsafe rendering path. The fix removed that conversion. This was a rendering failure in material presented as output. [Jenkins SECURITY-2888](https://www.jenkins.io/security/advisory/2022-11-15/)

**Lesson for Dupin.** Keep rows, markdown, icons, URLs and action proposals as typed data. Let host code decide how to display and activate them. Output rendering is part of the security boundary.

### Can the user still stop it?

#### 24 · Firefox add-on signing outage · May 2019

**Incident.** An expired shared intermediate certificate disabled the vast majority of add-ons as Firefox revalidated them. Mozilla’s review identified a mistaken assumption about expiry and missing future-date testing. An emergency delivery channel also interacted with telemetry preferences. [Technical account](https://hacks.mozilla.org/2019/05/technical-details-on-the-recent-firefox-add-on-outage/) · [Mozilla post-mortem](https://hacks.mozilla.org/2019/07/add-ons-outage-post-mortem-result/)

**Lesson for Dupin.** Test clock changes, key rollover, offline operation and recovery with optional telemetry disabled. Keep core launcher functions and local removal usable during a signing outage. Preserve authentication of new installations.

#### 25 · Firefox proxy extensions · June–October 2021

**Incident.** Mozilla found add-ons interfering with updates and blocklist retrieval. They had been installed by 455,000 users. Mozilla blocked the add-ons and introduced a fallback for critical requests. [Mozilla security response](https://blog.mozilla.org/security/2021/10/25/securing-the-proxy-api-for-firefox-add-ons/)

**Lesson for Dupin.** Keep recovery outside extension control. A local emergency stop must work offline. Apply authenticated revocation information to installed packages even when an extension is unhealthy. A proxy fallback must respect the host’s network policy.

## Seven empirical studies

These results answer different questions. Their populations, dates and methods differ. Adding their counts together would misrepresent the evidence.

1. **Calling a more powerful extension.** The DoubleX study examined 154,484 Chrome extensions. The researchers demonstrated exploitable data flows in 184 under their threat model. This was a research result, separate from evidence of attacks against users. Static analysis can catch useful classes of mistakes. Enforce who may invoke an operation at runtime even when both parties passed review. [DoubleX · 2021](https://cispa.de/en/research/publications/77765-doublex-statically-detecting-vulnerable-data-flows-in-browser-extensions-at-scale)
2. **Installed extensions leave traces.** Of 116,000 Chrome extensions studied, the authors could uniquely identify 4,446 from page styling changes. That establishes a mechanism for learning presence. It does not show that Dupin reveals every package or its grants. Keep search results, identifiers, errors and other observable outputs narrow. [Fingerprinting in Style · USENIX Security 2021](https://www.usenix.org/conference/usenixsecurity21/presentation/laperdrix)
3. **Activation has a source.** A separate study identified 4,971 extensions from their responses to interactions. Many lacked safeguards distinguishing simulated activity. For a keyboard-first launcher, the host must bind a gesture to the particular selected action, principal and current result generation. Never accept a guest’s assertion that an action was user-initiated. [The Dangers of Human Touch · USENIX Security 2022](https://www.usenix.org/conference/usenixsecurity22/presentation/solomos)
4. **Indirect data sharing.** An Android study observed side channels and communication between apps and SDKs that exposed identifiers and location beyond intended permissions. Review shared folders, logs, copied text and stores as separate paths. A second package should receive data only through a bounded, user-understood transfer. [50 Ways to Leak Your Data · USENIX Security 2019](https://www.usenix.org/conference/usenixsecurity19/presentation/reardon)
5. **How users read permission requests.** In a survey of 353 participants, respondents had limited knowledge of extensions’ actual technical powers and preferred statements they could understand concretely. This supports testing plain descriptions. It does not establish an optimal prompt frequency for Dupin. [Kariryaa et al. · SOUPS 2021](https://www.usenix.org/conference/soups2021/presentation/kariryaa)
6. **Access and transmission are different evidence.** Arcanum monitored flows involving seven sensitive websites and observed hundreds of Chrome extensions automatically extracting page content. A declaration describes potential authority. An activity indicator should report host-observed use separately, without storing the content itself. [Arcanum · USENIX Security 2024](https://www.usenix.org/conference/usenixsecurity24/presentation/xie-qinge)
7. **Revocation stops at distribution boundaries.** The authors identified 11 malicious extensions still on Edge after their Chrome counterparts had been removed for malware. They remained on Edge for an average of 551 days after removal from Chrome. Withdrawal needs a stable identity across mirrors, local caches and sync. A store takedown alone leaves existing copies to address. [Two Heads are Better Than One · MADWeb 2026](https://www.ndss-symposium.org/ndss-paper/auto-draft-713/) · [Paper](https://www.ndss-symposium.org/wp-content/uploads/madweb2026-27.pdf)

## What other platforms choose

These are documented engineering choices. Inclusion here makes no allegation of compromise.

| System                                                                                                                                                                                                                                                                                     | What to borrow or avoid                                                                                                                                                                                                                                                                                       |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [Chrome permission warnings](https://developer.chrome.com/docs/extensions/develop/concepts/permission-warnings) and [Firefox data consent](https://extensionworkshop.com/documentation/develop/best-practices-for-collecting-user-data-consents/)                                          | Chrome disables an extension pending acceptance when an update adds a warning-triggering permission. Some warnings collapse together. Firefox has built-in consent for collection and transmission. Dupin can review meaningful capability combinations and explain what the operation allows a user to send. |
| [Chrome Manifest V3](https://developer.chrome.com/docs/webstore/program-policies/mv3-requirements) and [cross-origin requests](https://developer.chrome.com/docs/extensions/develop/concepts/network-requests)                                                                             | Keep executable logic reviewable in the submitted package. Treat remote configuration as data with a strict schema. A privileged bridge should accept a bounded operation, with host validation of dispatch and destination.                                                                                  |
| [Chrome resource exposure](https://developer.chrome.com/docs/extensions/reference/manifest/web-accessible-resources), [Apple app visibility](https://developer.apple.com/videos/play/wwdc2015/703/) and [Android 11 visibility](https://developer.android.com/training/package-visibility) | Resources are private by default in Chrome. Apple explained why scheme queries need declarations. Android filters installed-package queries for apps targeting API 30 and later. Offer a host picker for an operation without disclosing the inventory, grants or credentials of candidate providers.         |
| [Raycast](https://developers.raycast.com/information/security) and [Alfred](https://www.alfredapp.com/help/kb/alfred-security/)                                                                                                                                                            | Raycast documents reviewed source, a shared Node child process, per-extension V8 isolates and no further per-extension restrictions on Node file or network operations. Alfred highlights user-inspectable workflows and API access. Adopt transparency while keeping Dupin’s narrower host permissions.      |
| [JetBrains](https://plugins.jetbrains.com/docs/marketplace/understanding-plugin-security.html) and [Obsidian](https://obsidian.md/help/plugin-security)                                                                                                                                    | JetBrains describes IDE-level access. Obsidian provides Restricted Mode and explains its limits on per-plugin restrictions. Give the user a master stop and per-package controls. Avoid granting every extension the application’s access.                                                                    |
| [VS Code host stalls](https://code.visualstudio.com/updates/v1_30), [extension bisect](https://code.visualstudio.com/blogs/2021/02/16/extension-bisect) and [GNOME Shell breakage](https://gjs.guide/extensions/overview/updates-and-breakage.html)                                        | A separate host can still let one plugin stall its peers. Runtime patching also couples extensions to internal implementation changes. Keep the SDK narrow, enforce per-package budgets and provide local recovery that identifies the affected package.                                                      |
| [Chrome service workers](https://developer.chrome.com/docs/extensions/develop/concepts/service-workers/lifecycle/)                                                                                                                                                                         | Worker state may disappear between events. With Dupin’s fresh engines, document what survives, what revocation clears and which operations can safely resume after interruption.                                                                                                                              |
