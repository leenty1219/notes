---
title: "init(asset:mindingInterval:)"
path: /documentation/avfoundation/avfragmentedassetminder/init(asset:mindinginterval:)
url: https://developer.apple.com/documentation/avfoundation/avfragmentedassetminder/init(asset:mindinginterval:)
kind: init
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(asset:mindingInterval:)

*Initializer*

Creates a fragmented asset minder that monitors the specified asset at the indicated minding interval.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(asset: any AVAsset & AVFragmentMinding, mindingInterval: TimeInterval)
```

## Parameters

- `asset`: The fragmented asset added to the fragmented asset minder.
- `mindingInterval`: The amount of time between checking to see if the system appended additional fragments to the minded asset.

## Return Value

The new fragmented asset minder.
