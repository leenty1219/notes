---
title: "encodedData"
path: /documentation/foundation/nskeyedarchiver/encodeddata
url: https://developer.apple.com/documentation/foundation/nskeyedarchiver/encodeddata
kind: property
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# encodedData

*Instance Property*

The encoded data for the archiver.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var encodedData: Data { get }
```

## Discussion

If encoding has not yet finished, invoking this property calls [`finishEncoding()`](finishencoding().md) and populates this property with the encoded data. If you initialized the keyed archiver with [`init(forWritingWith:)`](init(forwritingwith_)~5047bd.md) and a specific mutable data instance, this property contains that instance.

## See Also

### Archiving Data

- [`archivedData(withRootObject:requiringSecureCoding:)`](archiveddata(withrootobject_requiringsecurecoding_)~28ecff.md) — Encodes an object graph with the given root object into a data representation, optionally requiring secure coding.
- [`finishEncoding()`](finishencoding().md) — Instructs the receiver to construct the final data stream.
- [`outputFormat`](outputformat.md) — The format in which the receiver encodes its data.
- [`requiresSecureCoding`](requiressecurecoding.md) — Indicates whether the archiver requires all archived classes to resist object substitution attacks.
- [`archivedData(withRootObject:)`](archiveddata(withrootobject_)~fb3537.md) — Returns a data object that contains the encoded form of the object graph formed by the given root object. *(deprecated)*
- [`archiveRootObject(_:toFile:)`](archiverootobject(__tofile_)~3c8130.md) — Archives an object graph rooted at a given object to a file at a given path. *(deprecated)*
