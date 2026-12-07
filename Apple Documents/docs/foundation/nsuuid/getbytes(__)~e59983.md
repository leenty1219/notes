---
title: "getBytes(_:)"
path: /documentation/foundation/nsuuid/getbytes(_:)
url: https://developer.apple.com/documentation/foundation/nsuuid/getbytes(_:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getBytes(_:)

*Instance Method*

Returns the UUID as bytes.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getBytes(_ uuid: UnsafeMutablePointer<UInt8>)
```

## Parameters

- `uuid`: The value of uuid represented as raw bytes.

## See Also

### Get UUID Values

- [`uuidString`](uuidstring.md) — The UUID as a string.
