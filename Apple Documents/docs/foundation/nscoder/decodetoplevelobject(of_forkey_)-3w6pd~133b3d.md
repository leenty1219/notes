---
title: "decodeTopLevelObject(of:forKey:)"
path: /documentation/foundation/nscoder/decodetoplevelobject(of:forkey:)-3w6pd
url: https://developer.apple.com/documentation/foundation/nscoder/decodetoplevelobject(of:forkey:)-3w6pd
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 9.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# decodeTopLevelObject(of:forKey:)

*Instance Method*

Decode an object as one of several expected types, failing if the archived type does not match.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 9.0+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func decodeTopLevelObject<DecodedObjectType>(of cls: DecodedObjectType.Type, forKey key: String) throws -> DecodedObjectType? where DecodedObjectType : NSObject, DecodedObjectType : NSCoding
```

## Parameters

- `cls`: The expected class of the object being decoded.
- `key`: The key indicating the member to decode.

## Return Value

The decoded object, or `nil` if decoding fails.

## Discussion

If the coder responds [`true`](../../swift/true.md) to [`requiresSecureCoding`](requiressecurecoding.md), then the coder calls [`failWithError(_:)`](failwitherror(__)~80b2a6.md) in either the following cases:

- The class indicated by `cls` does not implement [`NSSecureCoding`](../nssecurecoding.md).
- The unarchived class does not match `cls`, nor do any of its superclasses.

If the coder does not require secure coding, it ignores the `cls` parameter and does not check the decoded object.

## See Also

### Decoding Top-Level Objects

- [`decodeObject(of:forKey:)`](decodeobject(of_forkey_)-7tmft~2feff9.md) — Decode an object as an expected type, failing if the archived type doesn’t match.
- [`decodeObject(of:forKey:)`](decodeobject(of_forkey_)-roif~f366d0.md) — Decode an object as one of several expected types, failing if the archived type doesn’t match any of the types.
- [`decodeTopLevelObject()`](decodetoplevelobject().md) — Decodes a previously-encoded object. *(deprecated)*
- [`decodeTopLevelObject(forKey:)`](decodetoplevelobject(forkey_)~9c9c5c.md) — Decodes the previously-encoded object associated by a key.
- [`decodeTopLevelObject(of:forKey:)`](decodetoplevelobject(of_forkey_)-5lnnn~51ad8c.md) — Decode an object as one of several expected types, failing if the archived type does not match.
