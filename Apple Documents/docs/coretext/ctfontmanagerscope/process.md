---
title: "CTFontManagerScope.process"
path: /documentation/coretext/ctfontmanagerscope/process
url: https://developer.apple.com/documentation/coretext/ctfontmanagerscope/process
kind: case
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontManagerScope.process

*Case*

The font is available to the current process for the duration of the process unless directly unregistered.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case process
```

## See Also

### Constants

- [`CTFontManagerScope.none`](none.md) — No scope is defined.
- [`CTFontManagerScope.persistent`](persistent.md) — The font is available to all processes for the current user session and will be available in subsequent sessions unless unregistered.
- [`CTFontManagerScope.session`](session.md) — The font is available to the current user session but won’t be available in subsequent sessions.
- [`user`](user.md) — The font is available to all processes for the current user session and will be available in subsequent sessions unless unregistered.
