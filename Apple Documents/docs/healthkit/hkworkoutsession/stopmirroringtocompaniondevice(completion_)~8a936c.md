---
title: "stopMirroringToCompanionDevice(completion:)"
path: /documentation/healthkit/hkworkoutsession/stopmirroringtocompaniondevice(completion:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/stopmirroringtocompaniondevice(completion:)
kind: method
module: HealthKit
platforms: "watchOS 10.0+"
---

# stopMirroringToCompanionDevice(completion:)

*Instance Method*

Stops mirroring the workout session to the companion iOS device.

**Availability:** watchOS 10.0+

```swift
func stopMirroringToCompanionDevice(completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: watchOS*

```swift
func stopMirroringToCompanionDevice() async throws
```
*Platforms: watchOS*

## Parameters

- `completion`: A block that the system calls when the stop request is complete. The system sets the following parameters:

  - **`success`**: A Boolean value that indicates whether the system successfully stopped mirroring the session.
- **`error`**: If `success` is [`false`](../../swift/false.md), this contains an object that describes the error. Otherwise, it’s `nil`.

## Discussion

Call this method in your watchOS app to stop the mirrored workout session on the companion iOS app. After the mirroring stops, the system calls the [`workoutSession(_:didDisconnectFromRemoteDeviceWithError:)`](../hkworkoutsessiondelegate/workoutsession(__diddisconnectfromremotedevicewitherror_)~f94279.md) method on the iOS companion’s session delegate.

```swift
session.end()

// Stop the workout builder and save the workout data.
do {
    try await builder.endCollection(at: Date())
    try await builder.finishWorkout()
} catch {
    // Handle the error here.
    fatalError("*** An error occurred while stoping the workout: \(error.localizedDescription) ***")
}

// Stop the mirrored workout on the iOS companion.
do {
    try await session.stopMirroringToCompanionDevice()
} catch {
    // Handle the error here.
    fatalError("*** An error occurred while stoping the mirrored workout: \(error.localizedDescription) ***")
}
```

## See Also

### Working with remote workout sessions

- [`startMirroringToCompanionDevice(completion:)`](startmirroringtocompaniondevice(completion_)~812017.md) — Starts mirroring the workout session to the companion iOS device.
- [`sendToRemoteWorkoutSession(data:completion:)`](sendtoremoteworkoutsession(data_completion_)~42100f.md) — Sends the provided data to the remote workout session.
