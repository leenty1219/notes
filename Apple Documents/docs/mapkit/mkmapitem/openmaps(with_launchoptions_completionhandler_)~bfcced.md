---
title: "openMaps(with:launchOptions:completionHandler:)"
path: /documentation/mapkit/mkmapitem/openmaps(with:launchoptions:completionhandler:)
url: https://developer.apple.com/documentation/mapkit/mkmapitem/openmaps(with:launchoptions:completionhandler:)
kind: method
module: MapKit
platforms: "macOS 14.4+"
---

# openMaps(with:launchOptions:completionHandler:)

*Type Method*

Opens the Maps app using the specified map items and options.

**Availability:** macOS 14.4+

```swift
class func openMaps(with mapItems: [MKMapItem], launchOptions: [String : Any]? = nil, completionHandler completion: (@Sendable (Bool) -> Void)? = nil)
```
*Platforms: macOS*

```swift
class func openMaps(with mapItems: [MKMapItem], launchOptions: [String : Any]? = nil) async -> Bool
```
*Platforms: macOS*

## Parameters

- `mapItems`: An array of map items to open in the Maps app.
- `launchOptions`: A dictionary of launch options to pass to the Maps app.
- `completion`: A completion block the system calls that indicates whether the request was successful.

## See Also

### Launching the Maps app

- [`openMaps(with:launchOptions:)`](openmaps(with_launchoptions_)~cc44ea.md) — Opens the Maps app and displays the specified map items.
- [`openMaps(with:launchOptions:from:completionHandler:)`](openmaps(with_launchoptions_from_completionhandler_)~85b55a.md) — Opens the Maps app from a particular scene using the specified map items and options.
- [`openInMaps(launchOptions:)`](openinmaps(launchoptions_)~1a99d2.md) — Opens the Maps app and displays the map item.
- [`openInMaps(launchOptions:completionHandler:)`](openinmaps(launchoptions_completionhandler_)~5ba306.md) — Opens the Maps app and displays the map item.
- [`openInMaps(launchOptions:from:completionHandler:)`](openinmaps(launchoptions_from_completionhandler_)~cedb49.md) — Opens the Maps app from a particular scene using the specified options.
