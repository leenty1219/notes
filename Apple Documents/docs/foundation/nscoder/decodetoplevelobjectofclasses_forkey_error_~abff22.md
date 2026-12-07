---
title: "decodeTopLevelObjectOfClasses:forKey:error:"
path: /documentation/foundation/nscoder/decodetoplevelobjectofclasses:forkey:error:
url: https://developer.apple.com/documentation/foundation/nscoder/decodetoplevelobjectofclasses:forkey:error:
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# decodeTopLevelObjectOfClasses:forKey:error:

*Instance Method*

Decode an object as one of several expected types, failing if the archived type does not match.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (id) decodeTopLevelObjectOfClasses:(NSSet<Class> *) classes forKey:(NSString *) key error:(NSError **) error;
```

## Parameters

- `classes`: A set of expected classes that the object being decoded should match at least one of.
- `key`: The archive key indicating the member to decode.
- `error`: On return, an [`NSError`](../nserror.md) indicating why decoding failed, or `nil` if no error occurred.

## Return Value

The decoded object, or `nil` if decoding fails.

## Discussion

This method is equivalent to [`decodeObject(of:forKey:)`](decodeobject(of_forkey_)-roif~f366d0.md), but allows you to specify a set of classes that the decoded object can match. If [`requiresSecureCoding`](requiressecurecoding.md) is [`true`](../../swift/true.md), the decoded object’s class must be a member of the classes parameter, or a sublcass of a member.

## See Also

### Decoding Top-Level Objects

- [`decodeTopLevelObjectOfClass:forKey:error:`](decodetoplevelobjectofclass_forkey_error_~349652.md) — Decode an object as an expected type, failing if the archived type does not match.
- [`decodeTopLevelObjectAndReturnError:`](decodetoplevelobjectandreturnerror_~f4ec12.md) — Decodes a previously-encoded object, populating an error if decoding fails.
- [`decodeTopLevelObjectForKey:error:`](decodetoplevelobjectforkey_error_~c202b0.md) — Decodes the previously-encoded object associated by a key, populating an error if decoding fails.
