---
title: "geocodeAddressString(_:inRegionCenteredAt:inRegionRadius:preferredLocale:completionHandler:)"
path: /documentation/corelocation/clgeocoder/geocodeaddressstring(_:inregioncenteredat:inregionradius:preferredlocale:completionhandler:)
url: https://developer.apple.com/documentation/corelocation/clgeocoder/geocodeaddressstring(_:inregioncenteredat:inregionradius:preferredlocale:completionhandler:)
kind: method
module: Core Location
platforms: "visionOS 1.0+ (deprecated 26.0)"
---

# geocodeAddressString(_:inRegionCenteredAt:inRegionRadius:preferredLocale:completionHandler:)

*Instance Method*

**Availability:** visionOS 1.0+ (deprecated 26.0)

```swift
func geocodeAddressString(_ addressString: String, inRegionCenteredAt centroid: CLLocationCoordinate2D, inRegionRadius radius: CLLocationDistance, preferredLocale locale: Locale?, completionHandler: @escaping @Sendable ([CLPlacemark]?, (any Error)?) -> Void)
```
*Platforms: visionOS*

```swift
func geocodeAddressString(_ addressString: String, inRegionCenteredAt centroid: CLLocationCoordinate2D, inRegionRadius radius: CLLocationDistance, preferredLocale locale: Locale?) async throws -> [CLPlacemark]
```
*Platforms: visionOS*
