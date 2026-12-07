---
title: "completeWhenUserInactive"
path: /documentation/foundation/urlfileprotection/completewhenuserinactive
url: https://developer.apple.com/documentation/foundation/urlfileprotection/completewhenuserinactive
kind: property
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# completeWhenUserInactive

*Type Property*

An option that instructs the system to store the file in an encrypted format on-disk that your app can access only after device unlock and before expiration.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static let completeWhenUserInactive: URLFileProtection
```

## Discussion

After the first unlock, your app can access the file and continue to access it even if the person using it subsequently locks the device. After access expires, your app can’t access the file until the person using the device unlocks it again.

## See Also

### Protection levels

- [`complete`](complete.md) — An option that instructs the system to store the file in an encrypted format on-disk that your app can’t access for reading or writing to while the device is locked or booting.
- [`completeUnlessOpen`](completeunlessopen.md) — An option that instructs the system to store the file in an encrypted format on-disk after it closes.
- [`completeUntilFirstUserAuthentication`](completeuntilfirstuserauthentication.md) — An option that instructs the system to store the file in an encrypted format on-disk that your app can’t access until after the device boots.
- [`none`](none.md) — An option that indicates the file has no special protections associated with it.
