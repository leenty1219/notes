---
title: "fragmentedAssetMinderWithAsset:mindingInterval:"
path: /documentation/avfoundation/avfragmentedassetminder/fragmentedassetminderwithasset:mindinginterval:
url: https://developer.apple.com/documentation/avfoundation/avfragmentedassetminder/fragmentedassetminderwithasset:mindinginterval:
kind: method
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+"
---

# fragmentedAssetMinderWithAsset:mindingInterval:

*Type Method*

Creates a fragmented asset minder containing the specified asset and minding interval.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+

```occ
+ (instancetype) fragmentedAssetMinderWithAsset:(AVAsset<AVFragmentMinding> *) asset mindingInterval:(NSTimeInterval) mindingInterval;
```

## Parameters

- `asset`: The fragmented asset added to the fragmented asset minder.
- `mindingInterval`: The amount of time between checking to see if the system appended additional fragments to the minded asset.

## Return Value

The new fragmented asset minder.

## See Also

### Creating an asset minder

- [`init(asset:mindingInterval:)`](init(asset_mindinginterval_)~780597.md) — Creates a fragmented asset minder that monitors the specified asset at the indicated minding interval.
