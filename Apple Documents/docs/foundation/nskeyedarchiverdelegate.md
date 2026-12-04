---
title: "NSKeyedArchiverDelegate"
path: /documentation/foundation/nskeyedarchiverdelegate
url: https://developer.apple.com/documentation/foundation/nskeyedarchiverdelegate
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSKeyedArchiverDelegate

*Protocol*

The optional methods implemented by the delegate of a keyed archiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol NSKeyedArchiverDelegate : NSObjectProtocol
```

## Topics

### Encoding Data and Objects

- [`archiver(_:didEncode:)`](nskeyedarchiverdelegate/archiver(__didencode_)~8f989b.md) — Informs the delegate that a given object has been encoded.
- [`archiverDidFinish(_:)`](nskeyedarchiverdelegate/archiverdidfinish(__)~a7d507.md) — Notifies the delegate that encoding has finished.
- [`archiver(_:willEncode:)`](nskeyedarchiverdelegate/archiver(__willencode_)~8815b9.md) — Informs the delegate that `object` is about to be encoded.
- [`archiverWillFinish(_:)`](nskeyedarchiverdelegate/archiverwillfinish(__)~b60b01.md) — Notifies the delegate that encoding is about to finish.
- [`archiver(_:willReplace:with:)`](nskeyedarchiverdelegate/archiver(__willreplace_with_)~abbb43.md) — Informs the delegate that one given object is being substituted for another given object.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Keyed Archivers

- [`NSKeyedArchiver`](nskeyedarchiver.md) — An encoder that stores an object’s data to an archive referenced by keys.
- [`NSKeyedUnarchiver`](nskeyedunarchiver.md) — A decoder that restores data from an archive referenced by keys.
- [`NSKeyedUnarchiverDelegate`](nskeyedunarchiverdelegate.md) — The optional methods implemented by the delegate of a keyed unarchiver.
- [`NSCoder`](nscoder.md) — An abstract class that serves as the basis for objects that enable archiving and distribution of other objects.
- [`NSSecureUnarchiveFromDataTransformer`](nssecureunarchivefromdatatransformer.md) — A value transformer that converts data to and from classes that support secure coding.
