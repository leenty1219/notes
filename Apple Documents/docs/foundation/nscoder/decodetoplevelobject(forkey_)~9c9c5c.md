---
title: "decodeTopLevelObject(forKey:)"
path: /documentation/foundation/nscoder/decodetoplevelobject(forkey:)
url: https://developer.apple.com/documentation/foundation/nscoder/decodetoplevelobject(forkey:)
kind: method
module: Foundation
platforms: "iOS 9.0+ (deprecated 27.2), iPadOS 9.0+ (deprecated 27.2), Mac Catalyst 9.0+ (deprecated 27.2), macOS 10.11+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2), Swift 4.0+"
---

# decodeTopLevelObject(forKey:)

*Instance Method*

Decodes the previously-encoded object associated by a key.

**Availability:** iOS 9.0+ (deprecated 27.2), iPadOS 9.0+ (deprecated 27.2), Mac Catalyst 9.0+ (deprecated 27.2), macOS 10.11+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2), Swift 4.0+

```swift
@nonobjc func decodeTopLevelObject(forKey key: String) throws -> Any?
```

## Parameters

- `key`: The key that identifies the object to decode.

## Return Value

The decoded object, or `nil` if decoding fails.

## See Also

### Decoding Top-Level Objects

- [`decodeObject(of:forKey:)`](decodeobject(of_forkey_)-7tmft~2feff9.md) — Decode an object as an expected type, failing if the archived type doesn’t match.
- [`decodeObject(of:forKey:)`](decodeobject(of_forkey_)-roif~f366d0.md) — Decode an object as one of several expected types, failing if the archived type doesn’t match any of the types.
- [`decodeTopLevelObject()`](decodetoplevelobject().md) — Decodes a previously-encoded object. *(deprecated)*
- [`decodeTopLevelObject(of:forKey:)`](decodetoplevelobject(of_forkey_)-3w6pd~133b3d.md) — Decode an object as one of several expected types, failing if the archived type does not match.
- [`decodeTopLevelObject(of:forKey:)`](decodetoplevelobject(of_forkey_)-5lnnn~51ad8c.md) — Decode an object as one of several expected types, failing if the archived type does not match.
