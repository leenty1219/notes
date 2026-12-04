---
title: "setAttributedString(_:)"
path: /documentation/foundation/nsmutableattributedstring/setattributedstring(_:)
url: https://developer.apple.com/documentation/foundation/nsmutableattributedstring/setattributedstring(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setAttributedString(_:)

*Instance Method*

Replaces the receiver’s entire contents with the characters and attributes of the given attributed string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setAttributedString(_ attrString: NSAttributedString)
```

## Parameters

- `attrString`: The attributed string whose characters and attributes replace those in the receiver.

## See Also

### Changing Characters and Attributes

- [`append(_:)`](append(__)~1fd0af.md) — Adds the characters and attributes of a given attributed string to the end of the receiver.
- [`insert(_:at:)`](insert(__at_)~2422c5.md) — Inserts the characters and attributes of the given attributed string into the receiver at the given index.
- [`replaceCharacters(in:with:)`](replacecharacters(in_with_)-1uaw7~da30f1.md) — Replaces the characters and attributes in a given range with the characters and attributes of the given attributed string.
