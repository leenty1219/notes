---
title: "second"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialprfassertionoutput-c.class/second
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialprfassertionoutput-c.class/second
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

## Discussion

If `input2` isn’t specified, this key is `nil`.

## See Also

### Accessing symmetric keys

- [`first`](first.md) — A symmetric key that’s unique to the passkey and derives from the first input.
