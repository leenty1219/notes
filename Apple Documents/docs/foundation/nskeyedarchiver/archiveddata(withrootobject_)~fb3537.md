---
title: "archivedData(withRootObject:)"
path: /documentation/foundation/nskeyedarchiver/archiveddata(withrootobject:)
url: https://developer.apple.com/documentation/foundation/nskeyedarchiver/archiveddata(withrootobject:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 12.0), iPadOS 2.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 5.0)"
---

# archivedData(withRootObject:)

*Type Method*

Returns a data object that contains the encoded form of the object graph formed by the given root object.

**Availability:** iOS 2.0+ (deprecated 12.0), iPadOS 2.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 5.0)

```swift
class func archivedData(withRootObject rootObject: Any) -> Data
```

## Parameters

- `rootObject`: The root of the object graph to archive.

## Return Value

An `NSData` object containing the encoded form of the object graph whose root object is `rootObject`. The format of the archive is [`PropertyListSerialization.PropertyListFormat.binary`](../propertylistserialization/propertylistformat/binary.md).

## See Also

### Archiving Data

- [`archivedData(withRootObject:requiringSecureCoding:)`](archiveddata(withrootobject_requiringsecurecoding_)~28ecff.md) — Encodes an object graph with the given root object into a data representation, optionally requiring secure coding.
- [`finishEncoding()`](finishencoding().md) — Instructs the receiver to construct the final data stream.
- [`encodedData`](encodeddata.md) — The encoded data for the archiver.
- [`outputFormat`](outputformat.md) — The format in which the receiver encodes its data.
- [`requiresSecureCoding`](requiressecurecoding.md) — Indicates whether the archiver requires all archived classes to resist object substitution attacks.
- [`archiveRootObject(_:toFile:)`](archiverootobject(__tofile_)~3c8130.md) — Archives an object graph rooted at a given object to a file at a given path. *(deprecated)*
