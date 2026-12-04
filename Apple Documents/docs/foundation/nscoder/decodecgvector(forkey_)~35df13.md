---
title: "decodeCGVector(forKey:)"
path: /documentation/foundation/nscoder/decodecgvector(forkey:)
url: https://developer.apple.com/documentation/foundation/nscoder/decodecgvector(forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# decodeCGVector(forKey:)

*Instance Method*

Decodes and returns the Core Graphics vector data associated with the specified key in the coder’s archive.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func decodeCGVector(forKey key: String) -> CGVector
```

## Parameters

- `key`: The key that identifies the vector.

## Return Value

The vector data.

## Discussion

Use this method to decode vector information that was previously encoded using the [`encode(_:forKey:)`](encode(__forkey_)-26fxa~9cdd0f.md) method.

## See Also

### Related Documentation

- [`encode(_:forKey:)`](encode(__forkey_)-26fxa~9cdd0f.md) — Encodes vector data and associates it with the specified key in the coder’s archive.

### Decoding Geometry-Based Data

- [`decodeCGAffineTransform(forKey:)`](decodecgaffinetransform(forkey_)~284a77.md) — Decodes and returns the Core Graphics affine transform structure associated with the specified key in the coder’s archive.
- [`decodeCGPoint(forKey:)`](decodecgpoint(forkey_)~2b654d.md) — Decodes and returns the Core Graphics point structure associated with the specified key in the coder’s archive.
- [`decodeCGRect(forKey:)`](decodecgrect(forkey_)~9251a6.md) — Decodes and returns the Core Graphics rectangle structure associated with the specified key in the coder’s archive.
- [`decodeCGSize(forKey:)`](decodecgsize(forkey_)~8a093e.md) — Decodes and returns the Core Graphics size structure associated with the specified key in the coder’s archive.
- [`decodeDirectionalEdgeInsets(forKey:)`](decodedirectionaledgeinsets(forkey_)~03c79a.md) — Decodes and returns the UIKit directional edge insets structure associated with the specified key in the coder’s archive.
- [`decodeUIEdgeInsets(forKey:)`](decodeuiedgeinsets(forkey_)~ae0e14.md) — Decodes and returns the UIKit edge insets structure associated with the specified key in the coder’s archive.
- [`decodeUIOffset(forKey:)`](decodeuioffset(forkey_)~0261c5.md) — Decodes and returns the UIKit offset structure associated with the specified key in the coder’s archive.
