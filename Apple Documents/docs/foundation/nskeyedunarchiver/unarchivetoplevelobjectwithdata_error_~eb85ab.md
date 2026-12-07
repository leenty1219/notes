---
title: "unarchiveTopLevelObjectWithData:error:"
path: /documentation/foundation/nskeyedunarchiver/unarchivetoplevelobjectwithdata:error:
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiver/unarchivetoplevelobjectwithdata:error:
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 12.0), iPadOS 2.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.11+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 5.0)"
---

# unarchiveTopLevelObjectWithData:error:

*Type Method*

Decodes a previously-archived object graph, returning the root object.

**Availability:** iOS 2.0+ (deprecated 12.0), iPadOS 2.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.11+ (deprecated 10.14), tvOS 9.0+ (deprecated 12.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 5.0)

```occ
+ (id) unarchiveTopLevelObjectWithData:(NSData *) data error:(NSError **) error;
```

## Parameters

- `data`: An object graph previously encoded by [`NSKeyedArchiver`](../nskeyedarchiver.md).
- `error`: On output, an error encountered during decoding, or `nil` if no error occurred.

## Return Value

The unarchived object, or `nil` if an error occurred.

## Discussion

This method produces an error if `data` does not contain valid keyed data.

## See Also

### Unarchiving Data

- [`unarchivedObjectOfClass:fromData:error:`](unarchivedobjectofclass_fromdata_error_~f0670b.md) — Decodes a previously-archived object graph, that returns the root object as the specified type.
- [`unarchivedObject(ofClasses:from:)`](unarchivedobject(ofclasses_from_)-b9t5~ae85a2.md) — Decodes a previously-archived object graph, returning the root object as one of the specified classes.
- [`requiresSecureCoding`](requiressecurecoding.md) — Indicates whether the receiver requires all unarchived classes to conform to [`NSSecureCoding`](../nssecurecoding.md).
- [`unarchiveObject(with:)`](unarchiveobject(with_)~18cc91.md) — Decodes and returns the object graph previously encoded by `NSKeyedArchiver` and stored in a given `NSData` object. *(deprecated)*
- [`unarchiveObject(withFile:)`](unarchiveobject(withfile_)~bc8d41.md) — Decodes and returns the object graph previously encoded by `NSKeyedArchiver` written to the file at a given path. *(deprecated)*
