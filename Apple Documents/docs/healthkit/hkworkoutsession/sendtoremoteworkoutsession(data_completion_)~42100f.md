---
title: "sendToRemoteWorkoutSession(data:completion:)"
path: /documentation/healthkit/hkworkoutsession/sendtoremoteworkoutsession(data:completion:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/sendtoremoteworkoutsession(data:completion:)
kind: method
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# sendToRemoteWorkoutSession(data:completion:)

*Instance Method*

Sends the provided data to the remote workout session.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func sendToRemoteWorkoutSession(data: Data, completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS, watchOS*

```swift
func sendToRemoteWorkoutSession(data: Data) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS, watchOS*

## Parameters

- `data`: A data object that contains the data your app is sending to the remote workout session.
- `completion`: A block that the system calls when the send attempt is complete. The system passes the following parameters:

  - **`success`**: A Boolean value that indicates whether the system successfully sent the data.
- **`error`**: If `sucess` is [`false`](../../swift/false.md), this contains an object that describes the error. Otherwise, it’s `nil`.

## Discussion

Call this method to send data to your remote workout session. You can send data from either the [`HKWorkoutSessionType.mirrored`](../hkworkoutsessiontype/mirrored.md) or [`HKWorkoutSessionType.primary`](../hkworkoutsessiontype/primary.md) session.

```swift
let archivedData = try? NSKeyedArchiver.archivedData(withRootObject: data, requiringSecureCoding: true)
guard let archivedData = archivedData, !archivedData.isEmpty else {
    // Handle the error here.
    fatalError("*** Encoded data is empty ***")
}

// Send the data to the companion iPhone.
Task {
    do {
        try await session.sendToRemoteWorkoutSession(data: archivedData)
    }
    catch {
        // Handle the error here.
        fatalError("*** An error occurred while sending the health data to the companion iPhone: \(error.localizedDescription) ***")
    }
}
```

## See Also

### Working with remote workout sessions

- [`startMirroringToCompanionDevice(completion:)`](startmirroringtocompaniondevice(completion_)~812017.md) — Starts mirroring the workout session to the companion iOS device.
- [`stopMirroringToCompanionDevice(completion:)`](stopmirroringtocompaniondevice(completion_)~8a936c.md) — Stops mirroring the workout session to the companion iOS device.
