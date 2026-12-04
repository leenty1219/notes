---
title: "decodeUIOffset(forKey:)"
path: /documentation/foundation/nscoder/decodeuioffset(forkey:)
url: https://developer.apple.com/documentation/foundation/nscoder/decodeuioffset(forkey:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# decodeUIOffset(forKey:)

*Instance Method*

Decodes and returns the UIKit offset structure associated with the specified key in the coder’s archive.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func decodeUIOffset(forKey key: String) -> UIOffset
```

## Parameters

- `key`: The key that identifies the offset.

## Return Value

The offset data.

## Discussion

Use this method to decode offset information that was previously encoded using the [`encode(_:forKey:)`](encode(__forkey_)-9d1qy~38a5b6.md) method.

## See Also

### Related Documentation

- [`encode(_:forKey:)`](encode(__forkey_)-9d1qy~38a5b6.md) — Encodes offset data and associates it with the specified key in the coder’s archive.

### Decoding Geometry-Based Data

- [`decodeCGAffineTransform(forKey:)`](decodecgaffinetransform(forkey_)~284a77.md) — Decodes and returns the Core Graphics affine transform structure associated with the specified key in the coder’s archive.
- [`decodeCGPoint(forKey:)`](decodecgpoint(forkey_)~2b654d.md) — Decodes and returns the Core Graphics point structure associated with the specified key in the coder’s archive.
- [`decodeCGRect(forKey:)`](decodecgrect(forkey_)~9251a6.md) — Decodes and returns the Core Graphics rectangle structure associated with the specified key in the coder’s archive.
- [`decodeCGSize(forKey:)`](decodecgsize(forkey_)~8a093e.md) — Decodes and returns the Core Graphics size structure associated with the specified key in the coder’s archive.
- [`decodeCGVector(forKey:)`](decodecgvector(forkey_)~35df13.md) — Decodes and returns the Core Graphics vector data associated with the specified key in the coder’s archive.
- [`decodeDirectionalEdgeInsets(forKey:)`](decodedirectionaledgeinsets(forkey_)~03c79a.md) — Decodes and returns the UIKit directional edge insets structure associated with the specified key in the coder’s archive.
- [`decodeUIEdgeInsets(forKey:)`](decodeuiedgeinsets(forkey_)~ae0e14.md) — Decodes and returns the UIKit edge insets structure associated with the specified key in the coder’s archive.
