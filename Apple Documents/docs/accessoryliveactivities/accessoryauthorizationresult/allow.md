---
title: "AccessoryAuthorizationResult.allow"
path: /documentation/accessoryliveactivities/accessoryauthorizationresult/allow
url: https://developer.apple.com/documentation/accessoryliveactivities/accessoryauthorizationresult/allow
kind: case
module: Accessory Live Activities
platforms: "iOS 26.5+, iPadOS 26.5+"
---

# AccessoryAuthorizationResult.allow

*Case*

An option that indicates the person allows Live Activity forwarding from all apps that support them.

**Availability:** iOS 26.5+, iPadOS 26.5+

```swift
case allow
```

## See Also

### Identifying the decision

- [`AccessoryAuthorizationResult.undetermined`](undetermined.md) — An option that indicates the system hasn’t shown the authorization prompt to the person.
- [`AccessoryAuthorizationResult.limited`](limited.md) — An option that indicates the person allows Live Activities from a selected subset of apps.
- [`AccessoryAuthorizationResult.deny`](deny.md) — An option that indicates the person doesn’t allow Live Activities.
