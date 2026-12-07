---
title: "style"
path: /documentation/foundation/personnamecomponentsformatter/style-swift.property
url: https://developer.apple.com/documentation/foundation/personnamecomponentsformatter/style-swift.property
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# style

*Instance Property*

The formatting style of the receiver.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var style: PersonNameComponentsFormatter.Style { get set }
```

## Discussion

Styles specify which name components are used to create a string representation, and how. Examples of name components formatter styles include `long` and `abbreviated`.

## See Also

### Configuring Formatter Behavior

- [`isPhonetic`](isphonetic.md) — A Boolean value that specifies whether the receiver should use only the phonetic representations of name components.
