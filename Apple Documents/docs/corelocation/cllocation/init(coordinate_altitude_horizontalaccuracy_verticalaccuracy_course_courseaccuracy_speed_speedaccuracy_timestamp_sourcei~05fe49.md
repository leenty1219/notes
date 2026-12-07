---
title: "init(coordinate:altitude:horizontalAccuracy:verticalAccuracy:course:courseAccuracy:speed:speedAccuracy:timestamp:sourceInfo:)"
path: /documentation/corelocation/cllocation/init(coordinate:altitude:horizontalaccuracy:verticalaccuracy:course:courseaccuracy:speed:speedaccuracy:timestamp:sourceinfo:)
url: https://developer.apple.com/documentation/corelocation/cllocation/init(coordinate:altitude:horizontalaccuracy:verticalaccuracy:course:courseaccuracy:speed:speedaccuracy:timestamp:sourceinfo:)
kind: init
module: Core Location
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(coordinate:altitude:horizontalAccuracy:verticalAccuracy:course:courseAccuracy:speed:speedAccuracy:timestamp:sourceInfo:)

*Initializer*

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(coordinate: CLLocationCoordinate2D, altitude: CLLocationDistance, horizontalAccuracy hAccuracy: CLLocationAccuracy, verticalAccuracy vAccuracy: CLLocationAccuracy, course: CLLocationDirection, courseAccuracy: CLLocationDirectionAccuracy, speed: CLLocationSpeed, speedAccuracy: CLLocationSpeedAccuracy, timestamp: Date, sourceInfo: CLLocationSourceInformation)
```

## See Also

### Creating a location object

- [`init(latitude:longitude:)`](init(latitude_longitude_)~c89867.md) — Creates a location object with the specified latitude and longitude.
- [`init(coordinate:altitude:horizontalAccuracy:verticalAccuracy:timestamp:)`](init(coordinate_altitude_horizontalaccuracy_verticalaccuracy_timestamp_)~29ba75.md) — Creates a location object with the specified coordinate and altitude information.
- [`init(coordinate:altitude:horizontalAccuracy:verticalAccuracy:course:speed:timestamp:)`](init(coordinate_altitude_horizontalaccuracy_verticalaccuracy_course_speed_timestamp_)~90dcb0.md) — Creates a location object with the specified coordinate, altitude, and course information.
- [`init(coordinate:altitude:horizontalAccuracy:verticalAccuracy:course:courseAccuracy:speed:speedAccuracy:timestamp:)`](init(coordinate_altitude_horizontalaccuracy_verticalaccuracy_course_courseaccuracy_speed_speedaccuracy_timestamp_)~ab139d.md) — Creates a location object with the specified coordinate, altitude, course, and accuracy information.
