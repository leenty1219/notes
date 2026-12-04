---
title: "CTCellularPlanStatusAuthorization.notAuthorized"
path: /documentation/coretelephony/ctcellularplanstatusauthorization/notauthorized
url: https://developer.apple.com/documentation/coretelephony/ctcellularplanstatusauthorization/notauthorized
kind: case
module: Core Telephony
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# CTCellularPlanStatusAuthorization.notAuthorized

*Case*

A status that indicates the person didn’t grant authorization, or explicitly denied it.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
case notAuthorized
```

## See Also

### Determining an authorization state

- [`CTCellularPlanStatusAuthorization.authorized`](authorized.md) — A status that indicates the person granted authorization to access cellular plan status information for the phone number.
- [`CTCellularPlanStatusAuthorization.restricted`](restricted.md) — A status that indicates a feature is unavailable for the given phone number.
- [`CTCellularPlanStatusAuthorization.notSupported`](notsupported.md) — A status that indicates the system can’t determine authorization.
