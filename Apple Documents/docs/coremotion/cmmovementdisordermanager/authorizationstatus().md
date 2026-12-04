---
title: "authorizationStatus()"
path: /documentation/coremotion/cmmovementdisordermanager/authorizationstatus()
url: https://developer.apple.com/documentation/coremotion/cmmovementdisordermanager/authorizationstatus()
kind: method
module: Core Motion
platforms: "watchOS 5.0+"
---

# authorizationStatus()

*Type Method*

A value indicating whether the user has authorized the app to monitor and query for movement disorder data.

**Availability:** watchOS 5.0+

```swift
class func authorizationStatus() -> CMAuthorizationStatus
```

## Discussion

The first time your app attempts to monitor or query for movement disorder data, the manager asks the user for permission to collect or retrieve their movement disorder data. To request permission, your app must set a motion usage description in its `Info.plist` file. For more information, see [Provide the motion usage description](../getting-movement-disorder-symptom-data.md#Provide-the-motion-usage-description).

## See Also

### Checking Availablility

- [`isAvailable()`](isavailable().md) — A Boolean value indicating whether the current device supports the movement disorder manager.
- [`version()`](version().md) — Returns a string that describes the movement disorder algorithm’s current version.
