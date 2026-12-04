---
title: "kCTFontPriorityProcess"
path: /documentation/coretext/kctfontpriorityprocess
url: https://developer.apple.com/documentation/coretext/kctfontpriorityprocess
kind: var
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCTFontPriorityProcess

*Global Variable*

Priority of fonts registered for the process.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCTFontPriorityProcess: Int { get }
```

## Discussion

Fonts registered for the process are in [`CTFontManagerScope.process`](ctfontmanagerscope/process.md).

## See Also

### Font Priority

- [`kCTFontPrioritySystem`](kctfontprioritysystem.md) — Priority of system fonts.
- [`kCTFontPriorityNetwork`](kctfontprioritynetwork.md) — Priority of network fonts.
- [`kCTFontPriorityComputer`](kctfontprioritycomputer.md) — Priority of computer local fonts.
- [`kCTFontPriorityUser`](kctfontpriorityuser.md) — Priority of local fonts.
- [`kCTFontPriorityDynamic`](kctfontprioritydynamic.md) — Priority of fonts registered dynamically, not located in a standard location.
