---
title: "rangingUnavailable"
path: /documentation/corelocation/clerror-swift.struct/rangingunavailable
url: https://developer.apple.com/documentation/corelocation/clerror-swift.struct/rangingunavailable
kind: property
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# rangingUnavailable

*Type Property*

A constant that indicates ranging is disabled.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var rangingUnavailable: CLError.Code { get }
```

## Discussion

This error might occur if the device is in Airplane mode or if Bluetooth or location services are disabled.

## See Also

### Getting general errors

- [`locationUnknown`](locationunknown.md) — A constant that indicates the location manager was unable to obtain a location value right now.
- [`denied`](denied.md) — A constant that indicates the user denied access to the location service.
- [`promptDeclined`](promptdeclined.md) — A constant that indicates the user didn’t grant the requested temporary authorization.
- [`network`](network.md) — A constant that indicates the network was unavailable or a network error occurred.
- [`headingFailure`](headingfailure.md) — A constant that indicates the location manager can’t determine the heading.
- [`rangingFailure`](rangingfailure.md) — A constant that indicates a general ranging error occurred.
- [`CLError.Code`](code.md) — Error codes returned by the location manager object.
