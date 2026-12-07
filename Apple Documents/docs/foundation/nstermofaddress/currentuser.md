---
title: "currentUser"
path: /documentation/foundation/nstermofaddress/currentuser
url: https://developer.apple.com/documentation/foundation/nstermofaddress/currentuser
kind: method
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# currentUser

*Type Method*

The term of address that should be used for addressing the user

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```occ
+ (instancetype) currentUser;
```

## Discussion

This term of address will only compare equal to another `+[NSTermOfAddress currentUser]`
