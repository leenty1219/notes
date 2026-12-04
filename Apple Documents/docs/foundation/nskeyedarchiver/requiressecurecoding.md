---
title: "requiresSecureCoding"
path: /documentation/foundation/nskeyedarchiver/requiressecurecoding
url: https://developer.apple.com/documentation/foundation/nskeyedarchiver/requiressecurecoding
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# requiresSecureCoding

*Instance Property*

Indicates whether the archiver requires all archived classes to resist object substitution attacks.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var requiresSecureCoding: Bool { get set }
```

## Parameters

- `flag`: [`true`](../../swift/true.md) if the receiver requires [`NSSecureCoding`](../nssecurecoding.md); [`false`](../../swift/false.md) if not.

## Discussion

If you set the archiver to require secure coding, it throws an exception if you attempt to archive a class which doesn’t conform to [`NSSecureCoding`](../nssecurecoding.md).

Note that the getter is on the superclass, [`NSCoder`](../nscoder.md). See [`NSCoder`](../nscoder.md) for more information about secure coding.

> **Note**
>
>  Enabling secure coding doesn’t change the output format of the archive. This means that you can encode archives with secure coding enabled, and decode them later with secure coding disabled.

## See Also

### Archiving Data

- [`archivedData(withRootObject:requiringSecureCoding:)`](archiveddata(withrootobject_requiringsecurecoding_)~28ecff.md) — Encodes an object graph with the given root object into a data representation, optionally requiring secure coding.
- [`finishEncoding()`](finishencoding().md) — Instructs the receiver to construct the final data stream.
- [`encodedData`](encodeddata.md) — The encoded data for the archiver.
- [`outputFormat`](outputformat.md) — The format in which the receiver encodes its data.
- [`archivedData(withRootObject:)`](archiveddata(withrootobject_)~fb3537.md) — Returns a data object that contains the encoded form of the object graph formed by the given root object. *(deprecated)*
- [`archiveRootObject(_:toFile:)`](archiverootobject(__tofile_)~3c8130.md) — Archives an object graph rooted at a given object to a file at a given path. *(deprecated)*
