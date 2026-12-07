---
title: "decodeObject(of:forKey:)"
path: /documentation/foundation/nscoder/decodeobject(of:forkey:)-roif
url: https://developer.apple.com/documentation/foundation/nscoder/decodeobject(of:forkey:)-roif
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# decodeObject(of:forKey:)

*Instance Method*

Decode an object as one of several expected types, failing if the archived type doesn’t match any of the types.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@nonobjc func decodeObject(of classes: [AnyClass]?, forKey key: String) -> Any?
```

## Parameters

- `classes`: An array of expected classes that the object being decoded should match at least one of.
- `key`: The key indicating the member to decode.

## Return Value

The decoded object, or `nil` if decoding fails.

## Discussion

This method is equivalent to [`decodeObject(of:forKey:)`](decodeobject(of_forkey_)-7tmft~2feff9.md), but accepts a set of classes that the decoded object can match. If [`requiresSecureCoding`](requiressecurecoding.md) is [`true`](../../swift/true.md), the decoded object’s class must be a member of the `classes` parameter, or a sublcass of a member.

## See Also

### Decoding Top-Level Objects

- [`decodeObject(of:forKey:)`](decodeobject(of_forkey_)-7tmft~2feff9.md) — Decode an object as an expected type, failing if the archived type doesn’t match.
- [`decodeTopLevelObject()`](decodetoplevelobject().md) — Decodes a previously-encoded object. *(deprecated)*
- [`decodeTopLevelObject(forKey:)`](decodetoplevelobject(forkey_)~9c9c5c.md) — Decodes the previously-encoded object associated by a key.
- [`decodeTopLevelObject(of:forKey:)`](decodetoplevelobject(of_forkey_)-3w6pd~133b3d.md) — Decode an object as one of several expected types, failing if the archived type does not match.
- [`decodeTopLevelObject(of:forKey:)`](decodetoplevelobject(of_forkey_)-5lnnn~51ad8c.md) — Decode an object as one of several expected types, failing if the archived type does not match.
