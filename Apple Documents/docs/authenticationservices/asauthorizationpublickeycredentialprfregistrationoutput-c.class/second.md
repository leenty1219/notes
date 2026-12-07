---
title: "second"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialprfregistrationoutput-c.class/second
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialprfregistrationoutput-c.class/second
kind: property
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# second

*Instance Property*

A second symmetric key that’s unique to the passkey, and derives from the second input, if specified.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```occ
@property (nonatomic, readonly, nullable) NSData * second;
```

## See Also

### Accessing symmetric keys

- [`first`](first.md) — A symmetric key that’s unique to the passkey and derives from the first input, if specified.
