---
title: "completeUntilFirstUserAuthentication"
path: /documentation/foundation/urlfileprotection/completeuntilfirstuserauthentication
url: https://developer.apple.com/documentation/foundation/urlfileprotection/completeuntilfirstuserauthentication
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# completeUntilFirstUserAuthentication

*Type Property*

An option that instructs the system to store the file in an encrypted format on-disk that your app can’t access until after the device boots.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 11.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let completeUntilFirstUserAuthentication: URLFileProtection
```

## Discussion

After the user unlocks the device for the first time, your app can access the file and continue to access it even if the user subsequently locks the device.

## See Also

### Protection levels

- [`complete`](complete.md) — An option that instructs the system to store the file in an encrypted format on-disk that your app can’t access for reading or writing to while the device is locked or booting.
- [`completeUnlessOpen`](completeunlessopen.md) — An option that instructs the system to store the file in an encrypted format on-disk after it closes.
- [`completeWhenUserInactive`](completewhenuserinactive.md) — An option that instructs the system to store the file in an encrypted format on-disk that your app can access only after device unlock and before expiration.
- [`none`](none.md) — An option that indicates the file has no special protections associated with it.
