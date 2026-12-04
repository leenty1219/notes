---
title: "kCTFontPriorityUser"
path: /documentation/coretext/kctfontpriorityuser
url: https://developer.apple.com/documentation/coretext/kctfontpriorityuser
kind: var
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCTFontPriorityUser

*Global Variable*

Priority of local fonts.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCTFontPriorityUser: Int { get }
```

## Discussion

Local fonts are located in user’s `Library/Fonts`.

## See Also

### Font Priority

- [`kCTFontPrioritySystem`](kctfontprioritysystem.md) — Priority of system fonts.
- [`kCTFontPriorityNetwork`](kctfontprioritynetwork.md) — Priority of network fonts.
- [`kCTFontPriorityComputer`](kctfontprioritycomputer.md) — Priority of computer local fonts.
- [`kCTFontPriorityDynamic`](kctfontprioritydynamic.md) — Priority of fonts registered dynamically, not located in a standard location.
- [`kCTFontPriorityProcess`](kctfontpriorityprocess.md) — Priority of fonts registered for the process.
