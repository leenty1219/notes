---
title: "archiver(_:didEncode:)"
path: /documentation/foundation/nskeyedarchiverdelegate/archiver(_:didencode:)
url: https://developer.apple.com/documentation/foundation/nskeyedarchiverdelegate/archiver(_:didencode:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# archiver(_:didEncode:)

*Instance Method*

Informs the delegate that a given object has been encoded.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func archiver(_ archiver: NSKeyedArchiver, didEncode object: Any?)
```

## Parameters

- `archiver`: The archiver that sent the message.
- `object`: The object that has been encoded. `object` may be `nil`.

## Discussion

The delegate might restore some state it had modified previously, or use this opportunity to keep track of the objects that are encoded.

This method is not called for conditional objects until they are actually encoded (if ever).

## See Also

### Related Documentation

- [Archives and Serializations Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Archiving/Archiving.html#//apple_ref/doc/uid/10000047i)

### Encoding Data and Objects

- [`archiverDidFinish(_:)`](archiverdidfinish(__)~a7d507.md) — Notifies the delegate that encoding has finished.
- [`archiver(_:willEncode:)`](archiver(__willencode_)~8815b9.md) — Informs the delegate that `object` is about to be encoded.
- [`archiverWillFinish(_:)`](archiverwillfinish(__)~b60b01.md) — Notifies the delegate that encoding is about to finish.
- [`archiver(_:willReplace:with:)`](archiver(__willreplace_with_)~abbb43.md) — Informs the delegate that one given object is being substituted for another given object.
