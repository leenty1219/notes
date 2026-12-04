---
title: "increaseLength(by:)"
path: /documentation/foundation/nsmutabledata/increaselength(by:)
url: https://developer.apple.com/documentation/foundation/nsmutabledata/increaselength(by:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# increaseLength(by:)

*Instance Method*

Increases the length of the receiver by a given number of bytes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func increaseLength(by extraLength: Int)
```

## Parameters

- `extraLength`: The number of bytes by which to increase the receiver’s length.

## Discussion

The additional bytes are all set to `0`.

> **Important**
>
>  Changing the length of a mutable data object invalidates any existing data pointers returned by the [`bytes`](../nsdata/bytes.md) or [`mutableBytes`](mutablebytes.md) properties.

## See Also

### Related Documentation

- [`length`](length.md) — The number of bytes contained in the mutable data object.

### Adding Bytes

- [`append(_:length:)`](append(__length_)~ac207d.md) — Appends to the receiver a given number of bytes from a given buffer.
- [`append(_:)`](append(__)~1fd0af.md) — Appends the content of another data object to the receiver.
