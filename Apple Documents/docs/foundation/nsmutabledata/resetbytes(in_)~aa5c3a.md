---
title: "resetBytes(in:)"
path: /documentation/foundation/nsmutabledata/resetbytes(in:)
url: https://developer.apple.com/documentation/foundation/nsmutabledata/resetbytes(in:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# resetBytes(in:)

*Instance Method*

Replaces with zeroes the contents of the receiver in a given range.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func resetBytes(in range: NSRange)
```

## Parameters

- `range`: The range within the contents of the receiver to be replaced by zeros. The range must not exceed the bounds of the receiver.

## Discussion

If the location of `range` isn’t within the receiver’s range of bytes, an `NSRangeException` is raised. The receiver is resized to accommodate the new bytes, if necessary.

## See Also

### Modifying Bytes

- [`replaceBytes(in:withBytes:)`](replacebytes(in_withbytes_)~3f1331.md) — Replaces with a given set of bytes a given range within the contents of the receiver.
- [`replaceBytes(in:withBytes:length:)`](replacebytes(in_withbytes_length_)~919536.md) — Replaces with a given set of bytes a given range within the contents of the receiver.
- [`setData(_:)`](setdata(__)~5eedc7.md) — Replaces the entire contents of the receiver with the contents of another data object.
