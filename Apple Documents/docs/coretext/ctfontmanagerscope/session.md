---
title: "CTFontManagerScope.session"
path: /documentation/coretext/ctfontmanagerscope/session
url: https://developer.apple.com/documentation/coretext/ctfontmanagerscope/session
kind: case
module: Core Text
platforms: "macOS 10.6+"
---

# CTFontManagerScope.session

*Case*

The font is available to the current user session but won’t be available in subsequent sessions.

**Availability:** macOS 10.6+

```swift
case session
```

## See Also

### Constants

- [`CTFontManagerScope.none`](none.md) — No scope is defined.
- [`CTFontManagerScope.process`](process.md) — The font is available to the current process for the duration of the process unless directly unregistered.
- [`CTFontManagerScope.persistent`](persistent.md) — The font is available to all processes for the current user session and will be available in subsequent sessions unless unregistered.
- [`user`](user.md) — The font is available to all processes for the current user session and will be available in subsequent sessions unless unregistered.
