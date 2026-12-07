---
title: "archiveRootObject(_:toFile:)"
path: /documentation/foundation/nskeyedarchiver/archiverootobject(_:tofile:)
url: https://developer.apple.com/documentation/foundation/nskeyedarchiver/archiverootobject(_:tofile:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 12.0), iPadOS 2.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 5.0)"
---

# archiveRootObject(_:toFile:)

*Type Method*

Archives an object graph rooted at a given object to a file at a given path.

**Availability:** iOS 2.0+ (deprecated 12.0), iPadOS 2.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 5.0)

```swift
class func archiveRootObject(_ rootObject: Any, toFile path: String) -> Bool
```

## Parameters

- `rootObject`: The root of the object graph to archive.
- `path`: The path of the file in which to write the archive.

## Return Value

[`true`](../../swift/true.md) if the operation was successful, otherwise [`false`](../../swift/false.md).

## Discussion

This method archives the graph formed by the root object to a data object, then atomically writes it to the given path. The format of the archive is [`PropertyListSerialization.PropertyListFormat.binary`](../propertylistserialization/propertylistformat/binary.md).

## See Also

### Archiving Data

- [`archivedData(withRootObject:requiringSecureCoding:)`](archiveddata(withrootobject_requiringsecurecoding_)~28ecff.md) — Encodes an object graph with the given root object into a data representation, optionally requiring secure coding.
- [`finishEncoding()`](finishencoding().md) — Instructs the receiver to construct the final data stream.
- [`encodedData`](encodeddata.md) — The encoded data for the archiver.
- [`outputFormat`](outputformat.md) — The format in which the receiver encodes its data.
- [`requiresSecureCoding`](requiressecurecoding.md) — Indicates whether the archiver requires all archived classes to resist object substitution attacks.
- [`archivedData(withRootObject:)`](archiveddata(withrootobject_)~fb3537.md) — Returns a data object that contains the encoded form of the object graph formed by the given root object. *(deprecated)*
