---
id: 01M8WWSSPVWW0TQ44SHT2AJYCJ
type: fact
created: 2026-12-03
updated: 2026-12-03
---

jira.sui.work failures (curl 35 LibreSSL SSL_ERROR_SYSCALL) come from the system proxy. Fixed 2026-11-26: jira.py (/Users/sui/.config/magpie/library/skills/jira/scripts/jira.py:77) now uses --noproxy "*", and ~/.zshrc no_proxy is "sui.work,m.sui.work,localhost,127.0.0.1" (new terminals only). Check the proxy first, not VPN. GitLab is https://m.sui.work (project iOS/MyMoney id 16, default branch develop), glab 1.122.0 installed, account kai_zhou (Developer). The mr-submit skill lives at /Users/sui/.config/magpie/library/skills/mr-submit/ (scripts/mr.py plan/submit, dry-run unless --yes, never merges).
