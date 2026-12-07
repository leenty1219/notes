---
title: "finalize()"
path: /documentation/cryptokit/hmac/finalize()
url: https://developer.apple.com/documentation/cryptokit/hmac/finalize()
kind: method
module: Apple CryptoKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# finalize()

*Instance Method*

Finalizes the message authentication computation and returns the computed code.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func finalize() -> HMAC<H>.MAC
```

## Return Value

The message authentication code.

## See Also

### Creating an authentication code iteratively

- [`init(key:)`](init(key_)~e2d317.md) — Creates a message authentication code generator.
- [`update(data:)`](update(data_)~b24748.md) — Updates the message authentication code computation with a block of data.
