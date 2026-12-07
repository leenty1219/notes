---
title: "user"
path: /documentation/coretext/ctfontmanagerscope/user
url: https://developer.apple.com/documentation/coretext/ctfontmanagerscope/user
kind: property
module: Core Text
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# user

*Type Property*

The font is available to all processes for the current user session and will be available in subsequent sessions unless unregistered.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static var user: CTFontManagerScope { get }
```

## See Also

### Constants

- [`CTFontManagerScope.none`](none.md) — No scope is defined.
- [`CTFontManagerScope.process`](process.md) — The font is available to the current process for the duration of the process unless directly unregistered.
- [`CTFontManagerScope.persistent`](persistent.md) — The font is available to all processes for the current user session and will be available in subsequent sessions unless unregistered.
- [`CTFontManagerScope.session`](session.md) — The font is available to the current user session but won’t be available in subsequent sessions.
