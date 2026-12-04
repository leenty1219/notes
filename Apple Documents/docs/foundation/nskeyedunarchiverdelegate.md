---
title: "NSKeyedUnarchiverDelegate"
path: /documentation/foundation/nskeyedunarchiverdelegate
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiverdelegate
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSKeyedUnarchiverDelegate

*Protocol*

The optional methods implemented by the delegate of a keyed unarchiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol NSKeyedUnarchiverDelegate : NSObjectProtocol
```

## Topics

### Decoding Objects

- [`unarchiver(_:cannotDecodeObjectOfClassName:originalClasses:)`](nskeyedunarchiverdelegate/unarchiver(__cannotdecodeobjectofclassname_originalclasses_)~61ec65.md) — Informs the delegate that the class with a given name is not available during decoding.
- [`unarchiver(_:didDecode:)`](nskeyedunarchiverdelegate/unarchiver(__diddecode_)~e677c7.md) — Informs the delegate that a given object has been decoded.
- [`unarchiver(_:willReplace:with:)`](nskeyedunarchiverdelegate/unarchiver(__willreplace_with_)~b3221d.md) — Informs the delegate that one object is being substituted for another.

### Finishing Decoding

- [`unarchiverDidFinish(_:)`](nskeyedunarchiverdelegate/unarchiverdidfinish(__)~771064.md) — Notifies the delegate that decoding has finished.
- [`unarchiverWillFinish(_:)`](nskeyedunarchiverdelegate/unarchiverwillfinish(__)~d81ebf.md) — Notifies the delegate that decoding is about to finish.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Keyed Archivers

- [`NSKeyedArchiver`](nskeyedarchiver.md) — An encoder that stores an object’s data to an archive referenced by keys.
- [`NSKeyedArchiverDelegate`](nskeyedarchiverdelegate.md) — The optional methods implemented by the delegate of a keyed archiver.
- [`NSKeyedUnarchiver`](nskeyedunarchiver.md) — A decoder that restores data from an archive referenced by keys.
- [`NSCoder`](nscoder.md) — An abstract class that serves as the basis for objects that enable archiving and distribution of other objects.
- [`NSSecureUnarchiveFromDataTransformer`](nssecureunarchivefromdatatransformer.md) — A value transformer that converts data to and from classes that support secure coding.
