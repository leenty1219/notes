---
title: "StartWorkoutIntent"
path: /documentation/appintents/startworkoutintent
url: https://developer.apple.com/documentation/appintents/startworkoutintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# StartWorkoutIntent

*Protocol*

An App Intent for starting a workout.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol StartWorkoutIntent : InstanceDisplayRepresentable, SystemIntent
```

## Mentioned in

- [Responding to the Action button on Apple Watch Ultra](actionbuttonarticle.md)
- [Configuring the runtime behavior of your app intents](configuring-the-runtime-behavior-of-your-app-intents.md)

## Overview

On Apple Watch Ultra, this intent registers a start workout action for the Action button. After installing your app, the user can select this action in Settings > Action Button by setting Action to Workout and App to your app.

When implementing this intent, define the following:

- A [`title`](appintent/title.md) property
- A [`workoutStyle`](startworkoutintent/workoutstyle-swift.property.md) property
- A list of [`suggestedWorkouts`](startworkoutintent/suggestedworkouts.md)
- A  [`displayRepresentation`](instancedisplayrepresentable/displayrepresentation.md) property
- A [`perform()`](appintent/perform().md) method

```swift
struct MyStartWorkoutIntent: StartWorkoutIntent {

    // Define the intent's title.
    static var title: LocalizedStringResource = "Start Workout"

    // Define a list of start workout intents that appear below the First Press
    // settings when someone sets your app as the workout app in
    // Settings > Action Button.
    static var suggestedWorkouts: [MyStartWorkoutIntent] = [MyStartWorkoutIntent()]

    // Define a parameter that specifies the type of workout that this
    // intent starts.
    @Parameter(title: "Start Workout Entity")
    var workoutStyle: WorkoutEnum

    // Define an init method that sets the default workout type.
    init() {
        workoutStyle = .workout
    }

    // Set the display representation based on the current workout style.
    var displayRepresentation: DisplayRepresentation {
        WorkoutEnum.caseDisplayRepresentations[workoutStyle] ??
        DisplayRepresentation(title: "Unknown")
    }

    // Launch your app when the system triggers this intent.
    static var openAppWhenRun: Bool { true }

    // Define the method that the system calls when it triggers this event.
    func perform() async throws -> some IntentResult {
        let workoutManager = MyWorkoutManager.shared
        await workoutManager.requestAuthorization()
        await workoutManager.startWorkout()
        return .result()
    }
}
```

> **Important**
>
> When defining the [`workoutStyle`](startworkoutintent/workoutstyle-swift.property.md) property, ensure that it adopts either the [`AppEnum`](appenum.md) or [`AppEntity`](appentity.md) protocol. Declare this property using the [`AppIntent.Parameter`](appintent/parameter.md) property wrapper.

For more information, see [Responding to the Action button on Apple Watch Ultra](actionbuttonarticle.md).

## Topics

### Creating an intent

- [`init(style:)`](startworkoutintent/init(style_)~81abce.md) — Creates a new intent for the specified workout style.

### Defining supported workouts

- [`WorkoutStyle`](startworkoutintent/workoutstyle-swift.associatedtype.md) — The type to use for defining the intent’s workout style.
- [`workoutStyle`](startworkoutintent/workoutstyle-swift.property.md) — The workout style for the intent.
- [`suggestedWorkouts`](startworkoutintent/suggestedworkouts.md) — A list of the supported workout styles.
- [`invalidateSuggestedWorkouts()`](startworkoutintent/invalidatesuggestedworkouts().md) — Tells the system when the list of suggested workouts changes.

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`CustomLocalizedStringResourceConvertible`](../foundation/customlocalizedstringresourceconvertible.md) — A type that provides an out-of-process localizable description.
- [`InstanceDisplayRepresentable`](instancedisplayrepresentable.md) — An interface for providing the visual representation for an instance of a specific type.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SystemIntent`](systemintent.md) — Designates intent types provided by App Intents.

## See Also

### Workout support

- [`PauseWorkoutIntent`](pauseworkoutintent.md) — An App Intent that lets someone pause your app’s current workout session.
- [`ResumeWorkoutIntent`](resumeworkoutintent.md) — An App Intent that lets someone resume your app’s paused workout session.
