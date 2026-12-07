---
title: "archiver(_:willReplace:with:)"
path: /documentation/foundation/nskeyedarchiverdelegate/archiver(_:willreplace:with:)
url: https://developer.apple.com/documentation/foundation/nskeyedarchiverdelegate/archiver(_:willreplace:with:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# archiver(_:willReplace:with:)

*Instance Method*

Informs the delegate that one given object is being substituted for another given object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func archiver(_ archiver: NSKeyedArchiver, willReplace object: Any?, with newObject: Any?)
```

## Parameters

- `archiver`: The archiver that sent the message.
- `object`: The object being replaced in the archive.
- `newObject`: The object replacing `object` in the archive.

## Discussion

This method is called even when the delegate itself is doing, or has done, the substitution. The delegate may use this method if it is keeping track of the encoded or decoded objects.

## See Also

### Encoding Data and Objects

- [`archiver(_:didEncode:)`](archiver(__didencode_)~8f989b.md) — Informs the delegate that a given object has been encoded.
- [`archiverDidFinish(_:)`](archiverdidfinish(__)~a7d507.md) — Notifies the delegate that encoding has finished.
- [`archiver(_:willEncode:)`](archiver(__willencode_)~8815b9.md) — Informs the delegate that `object` is about to be encoded.
- [`archiverWillFinish(_:)`](archiverwillfinish(__)~b60b01.md) — Notifies the delegate that encoding is about to finish.
