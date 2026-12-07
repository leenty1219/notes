---
title: "CTServiceRadioAccessTechnologyDidChange"
path: /documentation/foundation/nsnotification/name-swift.struct/ctserviceradioaccesstechnologydidchange
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/ctserviceradioaccesstechnologydidchange
kind: property
module: Foundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+"
---

# CTServiceRadioAccessTechnologyDidChange

*Type Property*

A notification that posts when radio access technology changes.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+

```swift
static let CTServiceRadioAccessTechnologyDidChange: NSNotification.Name
```

## Discussion

The notification’s `object` is a string that represents the identifier of the service with changes to its radio access technology.  Use this identifier as the key in [`serviceCurrentRadioAccessTechnology`](../../../coretelephony/cttelephonynetworkinfo/servicecurrentradioaccesstechnology.md) to get the value of the new radio access technology for the service.

## See Also

### Core Telephony

- [`CTRadioAccessTechnologyDidChange`](ctradioaccesstechnologydidchange.md) — The name of the notification indicating that the radio access technology changed for one of the services. *(deprecated)*
