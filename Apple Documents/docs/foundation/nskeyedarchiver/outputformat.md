---
title: "outputFormat"
path: /documentation/foundation/nskeyedarchiver/outputformat
url: https://developer.apple.com/documentation/foundation/nskeyedarchiver/outputformat
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# outputFormat

*Instance Property*

The format in which the receiver encodes its data.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var outputFormat: PropertyListSerialization.PropertyListFormat { get set }
```

## Discussion

The available formats are [`PropertyListSerialization.PropertyListFormat.xml`](../propertylistserialization/propertylistformat/xml.md) and [`PropertyListSerialization.PropertyListFormat.binary`](../propertylistserialization/propertylistformat/binary.md).

## See Also

### Archiving Data

- [`archivedData(withRootObject:requiringSecureCoding:)`](archiveddata(withrootobject_requiringsecurecoding_)~28ecff.md) — Encodes an object graph with the given root object into a data representation, optionally requiring secure coding.
- [`finishEncoding()`](finishencoding().md) — Instructs the receiver to construct the final data stream.
- [`encodedData`](encodeddata.md) — The encoded data for the archiver.
- [`requiresSecureCoding`](requiressecurecoding.md) — Indicates whether the archiver requires all archived classes to resist object substitution attacks.
- [`archivedData(withRootObject:)`](archiveddata(withrootobject_)~fb3537.md) — Returns a data object that contains the encoded form of the object graph formed by the given root object. *(deprecated)*
- [`archiveRootObject(_:toFile:)`](archiverootobject(__tofile_)~3c8130.md) — Archives an object graph rooted at a given object to a file at a given path. *(deprecated)*
