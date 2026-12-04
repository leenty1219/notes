---
title: "longitude"
path: /documentation/corespotlight/cssearchableitemattributeset/longitude
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemattributeset/longitude
kind: property
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# longitude

*Instance Property*

The longitude of the item, in degrees east of the prime meridian, expressed using the WGS84 datum.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
var longitude: NSNumber? { get set }
```

## Discussion

Negative values lie west of the prime meridian.

## See Also

### Describing places

- [`altitude`](altitude.md) — The altitude of the item in meters above sea level, expressed using the WGS84 datum.
- [`city`](city.md) — The city of the item’s origin according to guidelines that the provider establishes.
- [`country`](country.md) — The full, publishable name of the country or region in which the intellectual property of the item was created, according to guidelines the provider establishes.
- [`gpsAreaInformation`](gpsareainformation.md) — Information about the GPS area.
- [`gpsdop`](gpsdop.md) — The GPS dilution of precision value.
- [`gpsDateStamp`](gpsdatestamp.md) — The date and time related to the GPS value.
- [`gpsDestBearing`](gpsdestbearing.md) — The bearing to the destination point.
- [`gpsDestDistance`](gpsdestdistance.md) — The distance to the destination point.
- [`gpsDestLatitude`](gpsdestlatitude.md) — The latitude of the destination point.
- [`gpsDestLongitude`](gpsdestlongitude.md) — The longitude of the destination point.
- [`gpsDifferental`](gpsdifferental.md) — The differential correction applied to the GPS receiver.
- [`gpsMapDatum`](gpsmapdatum.md) — The geodetic data that the GPS receiver uses.
- [`gpsMeasureMode`](gpsmeasuremode.md) — The measurement precision mode in use by the GPS receiver.
- [`gpsProcessingMethod`](gpsprocessingmethod.md) — The location finding method that the GPS receiver uses.
- [`gpsStatus`](gpsstatus.md) — The status of the GPS receiver.
