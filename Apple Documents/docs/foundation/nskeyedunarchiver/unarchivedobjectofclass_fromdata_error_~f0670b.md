---
title: "unarchivedObjectOfClass:fromData:error:"
path: /documentation/foundation/nskeyedunarchiver/unarchivedobjectofclass:fromdata:error:
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiver/unarchivedobjectofclass:fromdata:error:
kind: method
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# unarchivedObjectOfClass:fromData:error:

*Type Method*

Decodes a previously-archived object graph, that returns the root object as the specified type.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```occ
+ (id) unarchivedObjectOfClass:(Class) cls fromData:(NSData *) data error:(NSError **) error;
```

## Parameters

- `cls`: The expected class of the root object.
- `data`: An object graph previously encoded by [`NSKeyedArchiver`](../nskeyedarchiver.md).
- `error`: If the return value is `nil`, an [`NSError`](../nserror.md) indicating why the unarchive operation failed.

## Return Value

The decoded root of the object graph, or `nil` if an error occurred.

## Discussion

This method produces an error if `data` does not contain valid keyed data.

> **Important**
>
>  Make sure you have adopted [`NSSecureCoding`](../nssecurecoding.md) in the types you decode. If any call to a `decode`-prefixed method fails, the default [`decodingFailurePolicy`](decodingfailurepolicy.md) sets the error rather than throwing an exception. In this case, the current and all subsequent decode calls return `0` or `nil`.

## See Also

### Unarchiving Data

- [`unarchivedObject(ofClasses:from:)`](unarchivedobject(ofclasses_from_)-b9t5~ae85a2.md) — Decodes a previously-archived object graph, returning the root object as one of the specified classes.
- [`requiresSecureCoding`](requiressecurecoding.md) — Indicates whether the receiver requires all unarchived classes to conform to [`NSSecureCoding`](../nssecurecoding.md).
- [`unarchiveObject(with:)`](unarchiveobject(with_)~18cc91.md) — Decodes and returns the object graph previously encoded by `NSKeyedArchiver` and stored in a given `NSData` object. *(deprecated)*
- [`unarchiveTopLevelObjectWithData:error:`](unarchivetoplevelobjectwithdata_error_~eb85ab.md) — Decodes a previously-archived object graph, returning the root object. *(deprecated)*
- [`unarchiveObject(withFile:)`](unarchiveobject(withfile_)~bc8d41.md) — Decodes and returns the object graph previously encoded by `NSKeyedArchiver` written to the file at a given path. *(deprecated)*
