---
title: "Deprecated symbols"
path: /documentation/corelocation/deprecated-symbols
url: https://developer.apple.com/documentation/corelocation/deprecated-symbols
kind: collectionGroup
module: Core Location
---

# Deprecated symbols

*API Collection*

Review unsupported symbols and their replacements.

## Topics

### Properties

- [`headingAvailable`](cllocationmanager/headingavailable-swift.property.md) — A Boolean value indicating whether the location manager is able to generate heading-related events. *(deprecated)*
- [`locationServicesEnabled`](cllocationmanager/locationservicesenabled-swift.property.md) — A Boolean value indicating whether location services are enabled on the device. *(deprecated)*
- [`purpose`](cllocationmanager/purpose.md) — An app-provided string that describes the reason for using location services. *(deprecated)*
- [`rangedRegions`](cllocationmanager/rangedregions.md) — The set of regions currently being tracked using ranging. *(deprecated)*

### Methods

- [`startMonitoring(for:)`](cllocationmanager/startmonitoring(for_)~e7d7cf.md) — Starts monitoring the specified region. *(deprecated)*
- [`stopMonitoring(for:)`](cllocationmanager/stopmonitoring(for_)~42d6bc.md) — Stops monitoring the specified region. *(deprecated)*
- [`regionMonitoringAvailable()`](cllocationmanager/regionmonitoringavailable().md) — Returns a Boolean value indicating whether region monitoring is supported on the current device. *(deprecated)*
- [`regionMonitoringEnabled()`](cllocationmanager/regionmonitoringenabled().md) — Returns a Boolean value indicating whether region monitoring is currently enabled. *(deprecated)*
- [`authorizationStatus()`](cllocationmanager/authorizationstatus().md) — Returns the app’s authorization status for using location services. *(deprecated)*
- [`startMonitoring(for:desiredAccuracy:)`](cllocationmanager/startmonitoring(for_desiredaccuracy_)~1c2f8c.md) — Starts monitoring the specified region for boundary crossings. *(deprecated)*
- [`requestState(for:)`](cllocationmanager/requeststate(for_)~da6bce.md) — Retrieves the state of a region asynchronously. *(deprecated)*
- [`startRangingBeacons(in:)`](cllocationmanager/startrangingbeacons(in_)~e1a88e.md) — Starts the delivery of notifications for the specified beacon region. *(deprecated)*
- [`stopRangingBeacons(in:)`](cllocationmanager/stoprangingbeacons(in_)~b430e0.md) — Stops the delivery of notifications for the specified beacon region. *(deprecated)*
- [`deferredLocationUpdatesAvailable()`](cllocationmanager/deferredlocationupdatesavailable().md) — Returns a Boolean value indicating whether the device supports deferred location updates. *(deprecated)*
- [`allowDeferredLocationUpdates(untilTraveled:timeout:)`](cllocationmanager/allowdeferredlocationupdates(untiltraveled_timeout_)~f204bf.md) — Asks the location manager to defer the delivery of location updates until the specified criteria are met. *(deprecated)*
- [`disallowDeferredLocationUpdates()`](cllocationmanager/disallowdeferredlocationupdates().md) — Cancels the deferral of location updates for this app. *(deprecated)*
