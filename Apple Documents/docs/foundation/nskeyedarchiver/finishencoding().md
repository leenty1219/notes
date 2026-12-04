---
title: "finishEncoding()"
path: /documentation/foundation/nskeyedarchiver/finishencoding()
url: https://developer.apple.com/documentation/foundation/nskeyedarchiver/finishencoding()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# finishEncoding()

*Instance Method*

Instructs the receiver to construct the final data stream.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func finishEncoding()
```

## Discussion

No more values can be encoded after this method is called. You must call this method when finished.

## See Also

### Related Documentation

- [`init(forWritingWith:)`](init(forwritingwith_)~5047bd.md) — Initializes an archiver to encode data into a given a mutable-data object. *(deprecated)*

### Archiving Data

- [`archivedData(withRootObject:requiringSecureCoding:)`](archiveddata(withrootobject_requiringsecurecoding_)~28ecff.md) — Encodes an object graph with the given root object into a data representation, optionally requiring secure coding.
- [`encodedData`](encodeddata.md) — The encoded data for the archiver.
- [`outputFormat`](outputformat.md) — The format in which the receiver encodes its data.
- [`requiresSecureCoding`](requiressecurecoding.md) — Indicates whether the archiver requires all archived classes to resist object substitution attacks.
- [`archivedData(withRootObject:)`](archiveddata(withrootobject_)~fb3537.md) — Returns a data object that contains the encoded form of the object graph formed by the given root object. *(deprecated)*
- [`archiveRootObject(_:toFile:)`](archiverootobject(__tofile_)~3c8130.md) — Archives an object graph rooted at a given object to a file at a given path. *(deprecated)*
