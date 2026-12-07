---
title: "kCTFontPriorityComputer"
path: /documentation/coretext/kctfontprioritycomputer
url: https://developer.apple.com/documentation/coretext/kctfontprioritycomputer
kind: var
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCTFontPriorityComputer

*Global Variable*

Priority of computer local fonts.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCTFontPriorityComputer: Int { get }
```

## Discussion

Computer local fonts are located in `/Library/Fonts`.

## See Also

### Font Priority

- [`kCTFontPrioritySystem`](kctfontprioritysystem.md) — Priority of system fonts.
- [`kCTFontPriorityNetwork`](kctfontprioritynetwork.md) — Priority of network fonts.
- [`kCTFontPriorityUser`](kctfontpriorityuser.md) — Priority of local fonts.
- [`kCTFontPriorityDynamic`](kctfontprioritydynamic.md) — Priority of fonts registered dynamically, not located in a standard location.
- [`kCTFontPriorityProcess`](kctfontpriorityprocess.md) — Priority of fonts registered for the process.
