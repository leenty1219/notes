---
title: "encode(_:forKey:)"
path: /documentation/foundation/nscoder/encode(_:forkey:)-6wq3n
url: https://developer.apple.com/documentation/foundation/nscoder/encode(_:forkey:)-6wq3n
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# encode(_:forKey:)

*Instance Method*

Encodes size information and associates it with the specified key in the coder’s archive.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func encode(_ size: CGSize, forKey key: String)
```

## Parameters

- `size`: The size information to encode.
- `key`: The key identifying the data.

## Discussion

When decoding the data from the archive, you pass the value in the `key` parameter to the corresponding [`decodeCGSize(forKey:)`](decodecgsize(forkey_)~8a093e.md) method to retrieve the data.

## See Also

### Related Documentation

- [`decodeCGSize(forKey:)`](decodecgsize(forkey_)~8a093e.md) — Decodes and returns the Core Graphics size structure associated with the specified key in the coder’s archive.

### Encoding Geometry-Based Data

- [`encode(_:forKey:)`](encode(__forkey_)-29jyx~a60f59.md) — Encodes an affine transform and associates it with the specified key in the receiver’s archive.
- [`encode(_:forKey:)`](encode(__forkey_)-7z9kc~13dd22.md) — Encodes a point and associates it with the specified key in the receiver’s archive.
- [`encode(_:forKey:)`](encode(__forkey_)-10qhm~7324d3.md) — Encodes a rectangle and associates it with the specified key in the receiver’s archive.
- [`encode(_:forKey:)`](encode(__forkey_)-26fxa~9cdd0f.md) — Encodes vector data and associates it with the specified key in the coder’s archive.
- [`encode(_:forKey:)`](encode(__forkey_)-7oo2n~fa288a.md) — Encodes directional edge inset data and associates it with the specified key in the coder’s archive.
- [`encode(_:forKey:)`](encode(__forkey_)-44zsc~9aae5c.md) — Encodes edge inset data and associates it with the specified key in the coder’s archive.
- [`encode(_:forKey:)`](encode(__forkey_)-9d1qy~38a5b6.md) — Encodes offset data and associates it with the specified key in the coder’s archive.
