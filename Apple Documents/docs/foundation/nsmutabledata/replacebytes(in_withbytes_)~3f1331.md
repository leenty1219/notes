---
title: "replaceBytes(in:withBytes:)"
path: /documentation/foundation/nsmutabledata/replacebytes(in:withbytes:)
url: https://developer.apple.com/documentation/foundation/nsmutabledata/replacebytes(in:withbytes:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# replaceBytes(in:withBytes:)

*Instance Method*

Replaces with a given set of bytes a given range within the contents of the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func replaceBytes(in range: NSRange, withBytes bytes: UnsafeRawPointer)
```

## Parameters

- `range`: The range within the receiver’s contents to replace with `bytes`. The range must not exceed the bounds of the receiver.
- `bytes`: The data to insert into the receiver’s contents.

## Discussion

If the location of `range` isn’t within the receiver’s range of bytes, an `NSRangeException` is raised. The receiver is resized to accommodate the new bytes, if necessary.

A sample using this method is given in [Working With Mutable Binary Data](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/BinaryData/Tasks/WorkingMutableData.html#//apple_ref/doc/uid/20002150).

## See Also

### Modifying Bytes

- [`replaceBytes(in:withBytes:length:)`](replacebytes(in_withbytes_length_)~919536.md) — Replaces with a given set of bytes a given range within the contents of the receiver.
- [`resetBytes(in:)`](resetbytes(in_)~aa5c3a.md) — Replaces with zeroes the contents of the receiver in a given range.
- [`setData(_:)`](setdata(__)~5eedc7.md) — Replaces the entire contents of the receiver with the contents of another data object.
