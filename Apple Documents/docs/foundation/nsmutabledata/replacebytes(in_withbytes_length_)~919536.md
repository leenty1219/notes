---
title: "replaceBytes(in:withBytes:length:)"
path: /documentation/foundation/nsmutabledata/replacebytes(in:withbytes:length:)
url: https://developer.apple.com/documentation/foundation/nsmutabledata/replacebytes(in:withbytes:length:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# replaceBytes(in:withBytes:length:)

*Instance Method*

Replaces with a given set of bytes a given range within the contents of the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func replaceBytes(in range: NSRange, withBytes replacementBytes: UnsafeRawPointer?, length replacementLength: Int)
```

## Parameters

- `range`: The range within the receiver’s contents to replace with `bytes`. The range must not exceed the bounds of the receiver.
- `replacementBytes`: The data to insert into the receiver’s contents.
- `replacementLength`: The number of bytes to take from `replacementBytes`.

## Discussion

If the length of `range` is not equal to `replacementLength`, the receiver is resized to accommodate the new bytes. Any bytes past `range` in the receiver are shifted to accommodate the new bytes. You can therefore pass `NULL` for `replacementBytes` and `0` for `replacementLength` to delete bytes in the receiver in the range `range`. You can also replace a range (which might be zero-length) with more bytes than the length of the range, which has the effect of insertion (or “replace some and insert more”).

## See Also

### Modifying Bytes

- [`replaceBytes(in:withBytes:)`](replacebytes(in_withbytes_)~3f1331.md) — Replaces with a given set of bytes a given range within the contents of the receiver.
- [`resetBytes(in:)`](resetbytes(in_)~aa5c3a.md) — Replaces with zeroes the contents of the receiver in a given range.
- [`setData(_:)`](setdata(__)~5eedc7.md) — Replaces the entire contents of the receiver with the contents of another data object.
