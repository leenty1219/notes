---
title: "CTFontManagerScope.persistent"
path: /documentation/coretext/ctfontmanagerscope/persistent
url: https://developer.apple.com/documentation/coretext/ctfontmanagerscope/persistent
kind: case
module: Core Text
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CTFontManagerScope.persistent

*Case*

The font is available to all processes for the current user session and will be available in subsequent sessions unless unregistered.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
case persistent
```

## See Also

### Constants

- [`CTFontManagerScope.none`](none.md) — No scope is defined.
- [`CTFontManagerScope.process`](process.md) — The font is available to the current process for the duration of the process unless directly unregistered.
- [`CTFontManagerScope.session`](session.md) — The font is available to the current user session but won’t be available in subsequent sessions.
- [`user`](user.md) — The font is available to all processes for the current user session and will be available in subsequent sessions unless unregistered.
