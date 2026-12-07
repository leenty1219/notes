---
title: "decodeTopLevelObjectAndReturnError:"
path: /documentation/foundation/nscoder/decodetoplevelobjectandreturnerror:
url: https://developer.apple.com/documentation/foundation/nscoder/decodetoplevelobjectandreturnerror:
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# decodeTopLevelObjectAndReturnError:

*Instance Method*

Decodes a previously-encoded object, populating an error if decoding fails.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (id) decodeTopLevelObjectAndReturnError:(NSError **) error;
```

## Parameters

- `error`: An [`NSError`](../nserror.md) reference. On return, if this value is not `nil`, it represents an error encountered while decoding.

## Return Value

The decoded object, or `nil` if decoding fails.

## See Also

### Decoding Top-Level Objects

- [`decodeTopLevelObjectOfClass:forKey:error:`](decodetoplevelobjectofclass_forkey_error_~349652.md) — Decode an object as an expected type, failing if the archived type does not match.
- [`decodeTopLevelObjectOfClasses:forKey:error:`](decodetoplevelobjectofclasses_forkey_error_~abff22.md) — Decode an object as one of several expected types, failing if the archived type does not match.
- [`decodeTopLevelObjectForKey:error:`](decodetoplevelobjectforkey_error_~c202b0.md) — Decodes the previously-encoded object associated by a key, populating an error if decoding fails.
