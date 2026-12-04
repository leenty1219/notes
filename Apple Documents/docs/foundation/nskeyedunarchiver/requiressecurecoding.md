---
title: "requiresSecureCoding"
path: /documentation/foundation/nskeyedunarchiver/requiressecurecoding
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiver/requiressecurecoding
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# requiresSecureCoding

*Instance Property*

Indicates whether the receiver requires all unarchived classes to conform to [`NSSecureCoding`](../nssecurecoding.md).

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var requiresSecureCoding: Bool { get set }
```

## Parameters

- `flag`: [`true`](../../swift/true.md) if the receiver requires [`NSSecureCoding`](../nssecurecoding.md); [`false`](../../swift/false.md) if not.

## Discussion

If you set the receiver to require secure coding, it will throw an exception if you attempt to unarchive a class which does not conform to [`NSSecureCoding`](../nssecurecoding.md).

The secure coding requirement for [`NSKeyedUnarchiver`](../nskeyedunarchiver.md) is designed to be set once at the top level and remain on. Once enabled, attempting to call `setRequiresSecureCoding:` with a value of [`false`](../../swift/false.md) will throw an exception. This is to prevent classes from selectively turning secure coding off.

Note that the getter is on the superclass, [`NSCoder`](../nscoder.md). See [`NSCoder`](../nscoder.md) for more information about secure coding.

## See Also

### Unarchiving Data

- [`unarchiveTopLevelObjectWithData(_:)`](unarchivetoplevelobjectwithdata(__)~5f4e1e.md) — Decodes a previously-archived object graph, and returns the root object.
- [`unarchivedObject(ofClass:from:)`](unarchivedobject(ofclass_from_)~386a85.md) — Decodes a previously-archived object graph, and returns the root object as the specified type.
- [`unarchivedObject(ofClasses:from:)`](unarchivedobject(ofclasses_from_)-b9t5~ae85a2.md) — Decodes a previously-archived object graph, returning the root object as one of the specified classes.
- [`unarchivedObject(ofClasses:from:)`](unarchivedobject(ofclasses_from_)-3h32t~2a7807.md) — Decodes a previously-archived object graph, returning the root object as one of the specified classes.
- [`unarchiveObject(with:)`](unarchiveobject(with_)~18cc91.md) — Decodes and returns the object graph previously encoded by `NSKeyedArchiver` and stored in a given `NSData` object. *(deprecated)*
- [`unarchiveObject(withFile:)`](unarchiveobject(withfile_)~bc8d41.md) — Decodes and returns the object graph previously encoded by `NSKeyedArchiver` written to the file at a given path. *(deprecated)*
