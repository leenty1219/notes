---
title: "issuer"
path: /documentation/authenticationservices/asimportablecredential/totp/issuer
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/totp/issuer
kind: property
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# issuer

*Instance Property*

The issuer of the generator, if any.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
var issuer: String?
```

## See Also

### Accessing TOTP properties

- [`secret`](secret.md) — The secret associated with this generator.
- [`period`](period.md) — The period, in seconds, used by the generator to refresh codes.
- [`digits`](digits.md) — The number of digits in the code used by the generator.
- [`algorithm`](algorithm-swift.property.md) — The algorithm used by the generator.
- [`ASImportableCredential.TOTP.Algorithm`](algorithm-swift.enum.md) — An enumeration of algorithm types that all importers are expected to support.
