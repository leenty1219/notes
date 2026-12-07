---
title: "init(activityType:start:end:duration:totalEnergyBurned:totalDistance:device:metadata:)"
path: /documentation/healthkit/hkworkout/init(activitytype:start:end:duration:totalenergyburned:totaldistance:device:metadata:)
url: https://developer.apple.com/documentation/healthkit/hkworkout/init(activitytype:start:end:duration:totalenergyburned:totaldistance:device:metadata:)
kind: init
module: HealthKit
platforms: "iOS 9.0+ (deprecated 17.0), iPadOS 9.0+ (deprecated 17.0), Mac Catalyst 13.0+ (deprecated 16.0), macOS 13.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 10.0)"
---

# init(activityType:start:end:duration:totalEnergyBurned:totalDistance:device:metadata:)

*Initializer*

Instantiates a new workout activity that includes the device that produced the sample data.

**Availability:** iOS 9.0+ (deprecated 17.0), iPadOS 9.0+ (deprecated 17.0), Mac Catalyst 13.0+ (deprecated 16.0), macOS 13.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 10.0)

```swift
convenience init(activityType workoutActivityType: HKWorkoutActivityType, start startDate: Date, end endDate: Date, duration: TimeInterval, totalEnergyBurned: HKQuantity?, totalDistance: HKQuantity?, device: HKDevice?, metadata: [String : Any]?)
```

## Parameters

- `workoutActivityType`: The type of activity performed during the workout. For a complete list of activity types, see [`HKWorkoutActivityType`](../hkworkoutactivitytype.md).
- `startDate`: The date and time when the activity started.
- `endDate`: The date and time when the activity ended. This date must be equal to or later than the start date.
- `duration`: A time interval representing the workout’s actual duration. Passing a nonzero value sets the workout’s [`duration`](duration.md) property. If you pass 0, this method calculates the [`duration`](duration.md) property based on the workout’s start and end dates.
- `totalEnergyBurned`: A quantity using energy units, or `nil`. This property sets the workout’s [`totalEnergyBurned`](totalenergyburned.md) property. It represents the total active energy burned during the workout.
- `totalDistance`: A quantity using length units, or `nil`. This property sets the workout’s [`totalDistance`](totaldistance.md) property.
- `device`: The device that generated the data for this sample.
- `metadata`: The metadata dictionary contains extra information describing this workout. The dictionary’s keys are all [`NSString`](../../foundation/nsstring.md) objects . The values may be [`NSString`](../../foundation/nsstring.md), [`NSNumber`](../../foundation/nsnumber.md), or [`NSDate`](../../foundation/nsdate.md) objects. For a complete list of predefined metadata keys, see Metadata Keys.

  Using predefined keys helps facilitate sharing data between apps; however, you are also encouraged to create your own, custom keys as needed to extend the workout’s capabilities.

## Return Value

A workout object with the provided duration, total energy burned, total distance, device, and metadata properties. The [`workoutEvents`](workoutevents.md) property is set to `nil`.

## Discussion

This method returns a workout with the specified duration, total energy burned, total distance, device, and metadata. The [`workoutEvents`](workoutevents.md) property is set to `nil`.

If the total energy burned or total distance are non-zero values, create a set of corresponding samples that add up to the calculated totals. Associate these samples with the workout by calling the health store’s [`add(_:to:completion:)`](../hkhealthstore/add(__to_completion_)~14943b.md) method.

**Swift**

```swift
let distance = HKQuantity(unit: HKUnit.mileUnit(), doubleValue: 5.2)
let energyBurned = HKQuantity(unit: HKUnit.kilocalorieUnit(), doubleValue: 259.0)
 
let device = HKDevice(name: deviceName,
                      manufacturer: manufacturerName,
                      model: modelName,
                      hardwareVersion: hardwareVersionNumber,
                      firmwareVersion: firmwareVersionNumber,
                      softwareVersion: softwareVersionNumber,
                      localIdentifier: localIdentifier,
                      UDIDeviceIdentifier: deviceIdentifier)
 
let metadata = [HKMetadataKeyIndoorWorkout:false]
 
let hike = HKWorkout(activityType: HKWorkoutActivityType.Hiking, startDate: start, endDate: end, duration: 9000, totalEnergyBurned: energyBurned, totalDistance: distance, device: device, metadata: metadata)
 
healthStore.saveObject(hike) { (success, error) -> Void in
    
    guard success else {
        // Perform proper error handling here...
        fatalError("*** An error occurred while saving this " +
            "workout: \(error?.localizedDescription)")
    }
}
```

**Objective-C**

```objc
 
HKQuantity *distance = [HKQuantity quantityWithUnit:[HKUnit mileUnit]
                                        doubleValue:5.2];
 
HKQuantity *energyBurned = [HKQuantity quantityWithUnit:[HKUnit kilocalorieUnit]
                                            doubleValue:259.0];
 
HKDevice *device = [[HKDevice alloc] initWithName:deviceName
                                     manufacturer:manufacturerName
                                            model:modelName
                                  hardwareVersion:hardwareVersionNumber
                                  firmwareVersion:firmwareVersionNumber
                                  softwareVersion:softwareVersionNumber
                                  localIdentifier:localIdentifier
                              UDIDeviceIdentifier:deviceIdentifier];
 
NSDictionary *metadata = @{HKMetadataKeyIndoorWorkout: @(NO)};
 
HKWorkout *hike = [HKWorkout workoutWithActivityType:HKWorkoutActivityTypeHiking
                                           startDate:start
                                             endDate:end
                                            duration:9000
                                   totalEnergyBurned:energyBurned
                                       totalDistance:distance
                                              device:device
                                            metadata:metadata];
 
[self.healthStore
 saveObject:hike
 withCompletion:^(BOOL success, NSError *error) {
 
     if (!success) {
         // Perform proper error handling here...
         NSLog(@"*** An error occurred while saving this "
               @"workout: %@ ***", error.localizedDescription);
 
         abort();
     }
 
 }];
```

## See Also

### Related Documentation

- [`workoutActivityType`](workoutactivitytype.md) — The type of activity performed during the workout.
- [`totalDistance`](totaldistance.md) — The total distance traveled during the workout. *(deprecated)*
- [`duration`](duration.md) — The workout’s duration.
- [`metadata`](../hkobject/metadata.md) — The metadata for this HealthKit object.
- [`totalEnergyBurned`](totalenergyburned.md) — The total active energy burned during the workout. *(deprecated)*
- [`workoutEvents`](workoutevents.md) — An array of workout event objects.

### Creating workouts

- [`init(activityType:start:end:)`](init(activitytype_start_end_)~46d0bf.md) — Instantiates a new workout. *(deprecated)*
- [`init(activityType:start:end:duration:totalEnergyBurned:totalDistance:metadata:)`](init(activitytype_start_end_duration_totalenergyburned_totaldistance_metadata_)~b1e19f.md) — Instantiates a new workout that includes the energy burned, distance, and metadata for the workout. *(deprecated)*
- [`init(activityType:start:end:workoutEvents:totalEnergyBurned:totalDistance:metadata:)`](init(activitytype_start_end_workoutevents_totalenergyburned_totaldistance_metadata_)~bc4e07.md) — Instantiates a new workout whose duration is calculated based on the start and end dates and the provided workout events. *(deprecated)*
- [`init(activityType:start:end:workoutEvents:totalEnergyBurned:totalDistance:device:metadata:)`](init(activitytype_start_end_workoutevents_totalenergyburned_totaldistance_device_metadata_)~f86b6f.md) — Instantiates a workout that includes both workout events and the device that produced the sample data. *(deprecated)*
- [`init(activityType:start:end:workoutEvents:totalEnergyBurned:totalDistance:totalFlightsClimbed:device:metadata:)`](init(activitytype_start_end_workoutevents_totalenergyburned_totaldistance_totalflightsclimbed_device_metadata_)~d48f16.md) — Instantiates a workout using a variety of data, including the number of flights of stairs climbed. *(deprecated)*
- [`init(activityType:start:end:workoutEvents:totalEnergyBurned:totalDistance:totalSwimmingStrokeCount:device:metadata:)`](init(activitytype_start_end_workoutevents_totalenergyburned_totaldistance_totalswimmingstrokecount_device_metadata_)~280ce5.md) — Instantiates a workout using a variety of data, including the number of strokes while swimming. *(deprecated)*
