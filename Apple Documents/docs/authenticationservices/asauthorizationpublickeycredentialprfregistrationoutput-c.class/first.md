---
title: "first"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialprfregistrationoutput-c.class/first
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialprfregistrationoutput-c.class/first
kind: property
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# first

*Instance Property*

A symmetric key that’s unique to the passkey and derives from the first input, if specified.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```occ
@property (nonatomic, readonly, nullable) NSData * first;
```

## See Also

### Accessing symmetric keys

- [`second`](second.md) — A second symmetric key that’s unique to the passkey, and derives from the second input, if specified.
