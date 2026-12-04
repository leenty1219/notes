---
title: "AccessoryAuthorizationResult.deny"
path: /documentation/accessoryliveactivities/accessoryauthorizationresult/deny
url: https://developer.apple.com/documentation/accessoryliveactivities/accessoryauthorizationresult/deny
kind: case
module: Accessory Live Activities
platforms: "iOS 26.5+, iPadOS 26.5+"
---

# AccessoryAuthorizationResult.deny

*Case*

An option that indicates the person doesn’t allow Live Activities.

**Availability:** iOS 26.5+, iPadOS 26.5+

```swift
case deny
```

## See Also

### Identifying the decision

- [`AccessoryAuthorizationResult.undetermined`](undetermined.md) — An option that indicates the system hasn’t shown the authorization prompt to the person.
- [`AccessoryAuthorizationResult.allow`](allow.md) — An option that indicates the person allows Live Activity forwarding from all apps that support them.
- [`AccessoryAuthorizationResult.limited`](limited.md) — An option that indicates the person allows Live Activities from a selected subset of apps.
