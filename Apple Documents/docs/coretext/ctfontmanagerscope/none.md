---
title: "CTFontManagerScope.none"
path: /documentation/coretext/ctfontmanagerscope/none
url: https://developer.apple.com/documentation/coretext/ctfontmanagerscope/none
kind: case
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontManagerScope.none

*Case*

No scope is defined.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case none
```

## See Also

### Constants

- [`CTFontManagerScope.process`](process.md) — The font is available to the current process for the duration of the process unless directly unregistered.
- [`CTFontManagerScope.persistent`](persistent.md) — The font is available to all processes for the current user session and will be available in subsequent sessions unless unregistered.
- [`CTFontManagerScope.session`](session.md) — The font is available to the current user session but won’t be available in subsequent sessions.
- [`user`](user.md) — The font is available to all processes for the current user session and will be available in subsequent sessions unless unregistered.
