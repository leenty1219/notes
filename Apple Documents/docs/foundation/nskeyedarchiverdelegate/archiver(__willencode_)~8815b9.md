---
title: "archiver(_:willEncode:)"
path: /documentation/foundation/nskeyedarchiverdelegate/archiver(_:willencode:)
url: https://developer.apple.com/documentation/foundation/nskeyedarchiverdelegate/archiver(_:willencode:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# archiver(_:willEncode:)

*Instance Method*

Informs the delegate that `object` is about to be encoded.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func archiver(_ archiver: NSKeyedArchiver, willEncode object: Any) -> Any?
```

## Parameters

- `archiver`: The archiver that sent the message.
- `object`: The object that is about to be encoded. This value is never `nil`.

## Return Value

Either `object` or a different object to be encoded in its stead. The delegate can also modify the coder state. If the delegate returns `nil`, `nil` is encoded.

## Discussion

This method is called after the original object may have replaced itself with [`replacementObject(for:)`](../../objectivec/nsobject-swift.class/replacementobject(for_)-60vwc~736ac0.md):.

This method is called whether or not the object is being encoded conditionally.

This method is not called for an object once a replacement mapping has been set up for that object (either explicitly, or because the object has previously been encoded). This method is also not called when `nil` is about to be encoded.

## See Also

### Encoding Data and Objects

- [`archiver(_:didEncode:)`](archiver(__didencode_)~8f989b.md) — Informs the delegate that a given object has been encoded.
- [`archiverDidFinish(_:)`](archiverdidfinish(__)~a7d507.md) — Notifies the delegate that encoding has finished.
- [`archiverWillFinish(_:)`](archiverwillfinish(__)~b60b01.md) — Notifies the delegate that encoding is about to finish.
- [`archiver(_:willReplace:with:)`](archiver(__willreplace_with_)~abbb43.md) — Informs the delegate that one given object is being substituted for another given object.
