---
title: "kCTFontPriorityNetwork"
path: /documentation/coretext/kctfontprioritynetwork
url: https://developer.apple.com/documentation/coretext/kctfontprioritynetwork
kind: var
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCTFontPriorityNetwork

*Global Variable*

Priority of network fonts.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCTFontPriorityNetwork: Int { get }
```

## Discussion

Network fonts are located in `/Network/Library/Fonts`.

## See Also

### Font Priority

- [`kCTFontPrioritySystem`](kctfontprioritysystem.md) — Priority of system fonts.
- [`kCTFontPriorityComputer`](kctfontprioritycomputer.md) — Priority of computer local fonts.
- [`kCTFontPriorityUser`](kctfontpriorityuser.md) — Priority of local fonts.
- [`kCTFontPriorityDynamic`](kctfontprioritydynamic.md) — Priority of fonts registered dynamically, not located in a standard location.
- [`kCTFontPriorityProcess`](kctfontpriorityprocess.md) — Priority of fonts registered for the process.
