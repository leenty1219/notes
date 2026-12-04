---
title: "HKAuthorizationRequestStatus.shouldRequest"
path: /documentation/healthkit/hkauthorizationrequeststatus/shouldrequest
url: https://developer.apple.com/documentation/healthkit/hkauthorizationrequeststatus/shouldrequest
kind: case
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# HKAuthorizationRequestStatus.shouldRequest

*Case*

The application has not yet requested authorization for all the specified data types.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
case shouldRequest
```

## See Also

### Statuses

- [`HKAuthorizationRequestStatus.unknown`](unknown.md) — The authorization request status could not be determined because an error occurred.
- [`HKAuthorizationRequestStatus.unnecessary`](unnecessary.md) — The application has already requested authorization for all the specified data types.
