---
title: "kCTFontPrioritySystem"
path: /documentation/coretext/kctfontprioritysystem
url: https://developer.apple.com/documentation/coretext/kctfontprioritysystem
kind: var
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCTFontPrioritySystem

*Global Variable*

Priority of system fonts.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCTFontPrioritySystem: Int { get }
```

## Discussion

System fonts are located in `/System/Library/Fonts`.

## See Also

### Font Priority

- [`kCTFontPriorityNetwork`](kctfontprioritynetwork.md) — Priority of network fonts.
- [`kCTFontPriorityComputer`](kctfontprioritycomputer.md) — Priority of computer local fonts.
- [`kCTFontPriorityUser`](kctfontpriorityuser.md) — Priority of local fonts.
- [`kCTFontPriorityDynamic`](kctfontprioritydynamic.md) — Priority of fonts registered dynamically, not located in a standard location.
- [`kCTFontPriorityProcess`](kctfontpriorityprocess.md) — Priority of fonts registered for the process.
