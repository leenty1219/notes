---
title: "setData(_:)"
path: /documentation/foundation/nsmutabledata/setdata(_:)
url: https://developer.apple.com/documentation/foundation/nsmutabledata/setdata(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setData(_:)

*Instance Method*

Replaces the entire contents of the receiver with the contents of another data object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setData(_ data: Data)
```

## Parameters

- `data`: The data object whose content replaces that of the receiver.

## Discussion

As part of its implementation, this method calls [`replaceBytes(in:withBytes:)`](replacebytes(in_withbytes_)~3f1331.md).

## See Also

### Modifying Bytes

- [`replaceBytes(in:withBytes:)`](replacebytes(in_withbytes_)~3f1331.md) — Replaces with a given set of bytes a given range within the contents of the receiver.
- [`replaceBytes(in:withBytes:length:)`](replacebytes(in_withbytes_length_)~919536.md) — Replaces with a given set of bytes a given range within the contents of the receiver.
- [`resetBytes(in:)`](resetbytes(in_)~aa5c3a.md) — Replaces with zeroes the contents of the receiver in a given range.
