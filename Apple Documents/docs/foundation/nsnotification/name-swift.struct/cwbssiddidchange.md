---
title: "CWBSSIDDidChange"
path: /documentation/foundation/nsnotification/name-swift.struct/cwbssiddidchange
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/cwbssiddidchange
kind: property
module: Foundation
platforms: "macOS 10.6+ (deprecated 10.10)"
---

# CWBSSIDDidChange

*Type Property*

**Availability:** macOS 10.6+ (deprecated 10.10)

```swift
static let CWBSSIDDidChange: NSNotification.Name
```

## Discussion

Posted when the BSSID of any WLAN interface changes. The *object* for this notification is the corresponding BSD interface name. This notification does not contain a *userInfo* dictionary.

## See Also

### Core WLAN

- [`CWCountryCodeDidChange`](cwcountrycodedidchange.md) *(deprecated)*
- [`CWLinkDidChange`](cwlinkdidchange.md) *(deprecated)*
- [`CWLinkQualityDidChange`](cwlinkqualitydidchange.md) *(deprecated)*
- [`CWModeDidChange`](cwmodedidchange.md) *(deprecated)*
- [`CWPowerDidChange`](cwpowerdidchange.md) *(deprecated)*
- [`CWSSIDDidChange`](cwssiddidchange.md) *(deprecated)*
- [`CWScanCacheDidUpdate`](cwscancachedidupdate.md) *(deprecated)*
