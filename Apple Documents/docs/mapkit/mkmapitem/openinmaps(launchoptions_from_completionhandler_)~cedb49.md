---
title: "openInMaps(launchOptions:from:completionHandler:)"
path: /documentation/mapkit/mkmapitem/openinmaps(launchoptions:from:completionhandler:)
url: https://developer.apple.com/documentation/mapkit/mkmapitem/openinmaps(launchoptions:from:completionhandler:)
kind: method
module: MapKit
platforms: "iOS 13.2+, iPadOS 13.2+, Mac Catalyst 13.2+, visionOS 1.0+"
---

# openInMaps(launchOptions:from:completionHandler:)

*Instance Method*

Opens the Maps app from a particular scene using the specified options.

**Availability:** iOS 13.2+, iPadOS 13.2+, Mac Catalyst 13.2+, visionOS 1.0+

```swift
func openInMaps(launchOptions: [String : Any]? = nil, from scene: UIScene?, completionHandler completion: (@Sendable (Bool) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

```swift
func openInMaps(launchOptions: [String : Any]? = nil, from scene: UIScene?) async -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

## Parameters

- `launchOptions`: A dictionary of launch options to pass to the Maps app.
- `scene`: The scene where the user interaction takes place.
- `completion`: A completion block the system calls that indicates whether the request was successful.

## See Also

### Launching the Maps app

- [`openMaps(with:launchOptions:)`](openmaps(with_launchoptions_)~cc44ea.md) — Opens the Maps app and displays the specified map items.
- [`openMaps(with:launchOptions:completionHandler:)`](openmaps(with_launchoptions_completionhandler_)~bfcced.md) — Opens the Maps app using the specified map items and options.
- [`openMaps(with:launchOptions:from:completionHandler:)`](openmaps(with_launchoptions_from_completionhandler_)~85b55a.md) — Opens the Maps app from a particular scene using the specified map items and options.
- [`openInMaps(launchOptions:)`](openinmaps(launchoptions_)~1a99d2.md) — Opens the Maps app and displays the map item.
- [`openInMaps(launchOptions:completionHandler:)`](openinmaps(launchoptions_completionhandler_)~5ba306.md) — Opens the Maps app and displays the map item.
