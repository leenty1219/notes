---
title: "metadata"
path: /documentation/healthkit/hkobject/metadata
url: https://developer.apple.com/documentation/healthkit/hkobject/metadata
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# metadata

*Instance Property*

The metadata for this HealthKit object.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
var metadata: [String : Any]? { get }
```

## Discussion

The metadata dictionary contains extra information describing this object. The dictionary’s keys are all [`NSString`](../../foundation/nsstring.md) objects. The values can be [`NSString`](../../foundation/nsstring.md) objects, [`NSNumber`](../../foundation/nsnumber.md) objects or [`NSDate`](../../foundation/nsdate.md) objects. For a complete list of predefined metadata keys, see [Metadata Keys](../metadata-keys.md).

Using predefined keys helps facilitate sharing data between apps; however, you are also encouraged to create your own, custom keys as needed to extend the HealthKit object’s capabilities.

You set an object’s metadata when you create the object by calling one of these methods (or a related method):

- [`init(type:quantity:start:end:metadata:)`](../hkquantitysample/init(type_quantity_start_end_metadata_)~91b453.md)
- [`init(type:value:start:end:metadata:)`](../hkcategorysample/init(type_value_start_end_metadata_)~ac77af.md)
- [`init(type:start:end:objects:metadata:)`](../hkcorrelation/init(type_start_end_objects_metadata_)~7f9de0.md)
- [`init(activityType:start:end:duration:totalEnergyBurned:totalDistance:metadata:)`](../hkworkout/init(activitytype_start_end_duration_totalenergyburned_totaldistance_metadata_)~b1e19f.md)

## See Also

### Accessing Properties

- [`uuid`](uuid.md) — The universally unique identifier (UUID) for this HealthKit object.
- [`device`](device.md) — The device that generated the data for this object.
- [`sourceRevision`](sourcerevision.md) — The app or device that created this object.
- [`source`](source.md) — A HealthKit source, representing the app or device that created this object. *(deprecated)*
