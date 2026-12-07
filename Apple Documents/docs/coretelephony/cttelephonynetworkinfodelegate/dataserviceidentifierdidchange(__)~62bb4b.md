---
title: "dataServiceIdentifierDidChange(_:)"
path: /documentation/coretelephony/cttelephonynetworkinfodelegate/dataserviceidentifierdidchange(_:)
url: https://developer.apple.com/documentation/coretelephony/cttelephonynetworkinfodelegate/dataserviceidentifierdidchange(_:)
kind: method
module: Core Telephony
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# dataServiceIdentifierDidChange(_:)

*Instance Method*

Informs the delegate when the identifier changes for the service that’s currently providing data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
optional func dataServiceIdentifierDidChange(_ identifier: String)
```

## Parameters

- `identifier`: The identifier of the service that’s currently providing data. Use this identifier as the key in [`serviceCurrentRadioAccessTechnology`](../cttelephonynetworkinfo/servicecurrentradioaccesstechnology.md) to get the value of the new radio access technology for the service.
