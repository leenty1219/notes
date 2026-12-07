---
title: "decodeObject(of:forKey:)"
path: /documentation/foundation/nscoder/decodeobject(of:forkey:)-7tmft
url: https://developer.apple.com/documentation/foundation/nscoder/decodeobject(of:forkey:)-7tmft
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# decodeObject(of:forKey:)

*Instance Method*

Decode an object as an expected type, failing if the archived type doesn’t match.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func decodeObject<DecodedObjectType>(of cls: DecodedObjectType.Type, forKey key: String) -> DecodedObjectType? where DecodedObjectType : NSObject, DecodedObjectType : NSCoding
```

## Parameters

- `cls`: The expected class of the object being decoded.
- `key`: The key indicating the member to decode.

## Return Value

The decoded object, or `nil` if decoding fails.

## Discussion

If the coder responds [`true`](../../swift/true.md) to [`requiresSecureCoding`](requiressecurecoding.md), then the coder calls [`failWithError(_:)`](failwitherror(__)~80b2a6.md) in either of the following cases:

- The class indicated by `cls` doesn’t implement [`NSSecureCoding`](../nssecurecoding.md).
- The unarchived class doesn’t match `cls`, nor do any of its superclasses.

If the coder doesn’t require secure coding, it ignores the `cls` parameter and does not check the decoded object.

## See Also

### Decoding Top-Level Objects

- [`decodeObject(of:forKey:)`](decodeobject(of_forkey_)-roif~f366d0.md) — Decode an object as one of several expected types, failing if the archived type doesn’t match any of the types.
- [`decodeTopLevelObject()`](decodetoplevelobject().md) — Decodes a previously-encoded object. *(deprecated)*
- [`decodeTopLevelObject(forKey:)`](decodetoplevelobject(forkey_)~9c9c5c.md) — Decodes the previously-encoded object associated by a key.
- [`decodeTopLevelObject(of:forKey:)`](decodetoplevelobject(of_forkey_)-3w6pd~133b3d.md) — Decode an object as one of several expected types, failing if the archived type does not match.
- [`decodeTopLevelObject(of:forKey:)`](decodetoplevelobject(of_forkey_)-5lnnn~51ad8c.md) — Decode an object as one of several expected types, failing if the archived type does not match.
