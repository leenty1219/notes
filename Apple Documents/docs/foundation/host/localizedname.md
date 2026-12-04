---
title: "localizedName"
path: /documentation/foundation/host/localizedname
url: https://developer.apple.com/documentation/foundation/host/localizedname
kind: property
module: Foundation
platforms: "macOS 10.6+ (deprecated 27.2)"
---

# localizedName

*Instance Property*

Returns the name used as by default when publishing `NSNetServices`.

**Availability:** macOS 10.6+ (deprecated 27.2)

```swift
var localizedName: String? { get }
```

## Return Value

A string containing the computer name.

## Discussion

This is the name displayed in the Finder sidebar, as well as in the Sharing preference panel.

This method only returns an `NSString` when sent to the [`current()`](current().md) instance, all other instances currently return `nil`.

This property is key-value observable.

## See Also

### Getting Host Information

- [`address`](address.md) — Returns one of the network addresses of the receiver. *(deprecated)*
- [`addresses`](addresses.md) — Returns all the network addresses of the receiver. *(deprecated)*
- [`name`](name.md) — Returns one of the hostnames of the receiver. *(deprecated)*
- [`names`](names.md) — Returns all the hostnames of the receiver. *(deprecated)*
