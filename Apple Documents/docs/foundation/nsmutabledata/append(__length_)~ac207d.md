---
title: "append(_:length:)"
path: /documentation/foundation/nsmutabledata/append(_:length:)
url: https://developer.apple.com/documentation/foundation/nsmutabledata/append(_:length:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# append(_:length:)

*Instance Method*

Appends to the receiver a given number of bytes from a given buffer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func append(_ bytes: UnsafeRawPointer, length: Int)
```

## Parameters

- `bytes`: A buffer containing data to append to the receiver’s content.
- `length`: The number of bytes from `bytes` to append.

## Discussion

A sample using this method can be found in [Working With Mutable Binary Data](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/BinaryData/Tasks/WorkingMutableData.html#//apple_ref/doc/uid/20002150).

## See Also

### Adding Bytes

- [`append(_:)`](append(__)~1fd0af.md) — Appends the content of another data object to the receiver.
- [`increaseLength(by:)`](increaselength(by_)~50feac.md) — Increases the length of the receiver by a given number of bytes.
