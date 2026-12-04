---
title: "append(_:)"
path: /documentation/foundation/nsmutabledata/append(_:)
url: https://developer.apple.com/documentation/foundation/nsmutabledata/append(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# append(_:)

*Instance Method*

Appends the content of another data object to the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func append(_ other: Data)
```

## Parameters

- `other`: The data object whose content is to be appended to the contents of the receiver.

## See Also

### Adding Bytes

- [`append(_:length:)`](append(__length_)~ac207d.md) — Appends to the receiver a given number of bytes from a given buffer.
- [`increaseLength(by:)`](increaselength(by_)~50feac.md) — Increases the length of the receiver by a given number of bytes.
