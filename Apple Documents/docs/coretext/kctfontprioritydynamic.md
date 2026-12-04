---
title: "kCTFontPriorityDynamic"
path: /documentation/coretext/kctfontprioritydynamic
url: https://developer.apple.com/documentation/coretext/kctfontprioritydynamic
kind: var
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCTFontPriorityDynamic

*Global Variable*

Priority of fonts registered dynamically, not located in a standard location.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCTFontPriorityDynamic: Int { get }
```

## Discussion

Dynamic fonts are either in [`user`](ctfontmanagerscope/user.md) or [`CTFontManagerScope.session`](ctfontmanagerscope/session.md).

## See Also

### Font Priority

- [`kCTFontPrioritySystem`](kctfontprioritysystem.md) — Priority of system fonts.
- [`kCTFontPriorityNetwork`](kctfontprioritynetwork.md) — Priority of network fonts.
- [`kCTFontPriorityComputer`](kctfontprioritycomputer.md) — Priority of computer local fonts.
- [`kCTFontPriorityUser`](kctfontpriorityuser.md) — Priority of local fonts.
- [`kCTFontPriorityProcess`](kctfontpriorityprocess.md) — Priority of fonts registered for the process.
