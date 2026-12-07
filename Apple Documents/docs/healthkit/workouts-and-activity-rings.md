---
title: "Workouts and activity rings"
path: /documentation/healthkit/workouts-and-activity-rings
url: https://developer.apple.com/documentation/healthkit/workouts-and-activity-rings
kind: collectionGroup
module: HealthKit
---

# Workouts and activity rings

*API Collection*

Manage workouts, workout sessions, and activity summaries.

## Overview

A workout is a sample that contains data about an exercise or fitness activity. You save workout data using the [`HKWorkout`](hkworkout.md) class. In many ways, workouts are identical to any other HealthKit sample—the same advice and APIs apply to both workouts and samples. However, workouts do have a number of unique features, described in [`HKWorkout`](hkworkout.md).

Workout sessions let you track the user’s activity on Apple Watch. While  a workout session is active, your app can continue to run in the background. This lets your app monitor the user and gather data throughout the activity. Additionally, it ensures that your app appears whenever the user checks their watch. After the session ends, your app saves the activity’s data as a workout sample. For more information on setting up and running workout sessions, see [`HKWorkoutSession`](hkworkoutsession.md).

The Activity Rings display a summary of the user’s daily activity on Apple Watch and in the Activity app. Activity summaries provide access to the data displayed in the user’s Move, Exercise, and Stand rings. To see how your workout samples contribute to these rings, see [Fill the Activity rings](hkworkout.md#Fill-the-Activity-rings). To learn more about accessing and displaying activity data in your app, see Activity rings.

Finally, workout routes record the user’s path during an outdoor activity (for example, while walking, running, or cycling). Routes can be associated with a workout sample. For more information, see [Creating a workout route](creating-a-workout-route.md) and [Reading route data](reading-route-data.md).

## Topics

### Samples

- [Adding samples to a workout](adding-samples-to-a-workout.md) — Create associated samples that add details to a workout.
- [Accessing condensed workout samples](accessing-condensed-workout-samples.md) — Read series data from condensed workouts.
- [Dividing a HealthKit workout into activities](dividing-a-healthkit-workout-into-activities.md) — Partition multisport and interval workouts into activities that represent the different parts of the workout.
- [`HKWorkout`](hkworkout.md) — A workout sample that stores information about a single physical activity.
- [`HKWorkoutActivity`](hkworkoutactivity.md) — An object that describes an activity within a longer workout.
- [`HKWorkoutBuilder`](hkworkoutbuilder.md) — A builder object that incrementally constructs a workout.
- [`HKWorkoutType`](hkworkouttype.md) — A type that identifies samples that store information about a workout.
- [`HKWorkoutTypeIdentifier`](hkworkouttypeidentifier.md) — The workout type identifier.
- [`HKWorkoutActivityType`](hkworkoutactivitytype.md) — The type of activity performed during a workout.
- [`HKWorkoutSessionType`](hkworkoutsessiontype.md) — The type of session.
- [`HKWorkoutEvent`](hkworkoutevent.md) — An object representing an important event during a workout.

### Sessions

- [Running workout sessions](running-workout-sessions.md) — Track a workout on Apple Watch.
- [Build a workout app for Apple Watch](build-a-workout-app-for-apple-watch.md) — Create your own workout app, quickly and easily, with HealthKit and SwiftUI.
- [Building a multidevice workout app](building-a-multidevice-workout-app.md) — Mirror a workout from a watchOS app to its companion iOS app, and perform bidirectional communication between them.
- [Building a workout app for iPhone and iPad](building-a-workout-app-for-iphone-and-ipad.md) — Start a workout in iOS, control it from the Lock Screen with App Intents, and present the workout status with Live Activities.
- [`HKWorkoutSession`](hkworkoutsession.md) — A session that tracks a person’s workout.
- [`HKWorkoutConfiguration`](hkworkoutconfiguration.md) — An object that contains configuration information about a workout session.
- [`HKWorkoutSessionState`](hkworkoutsessionstate.md) — A workout session’s state.
- [`HKLiveWorkoutBuilder`](hkliveworkoutbuilder.md) — A builder object that constructs a workout incrementally based on live data from an active workout session.
- [`HKLiveWorkoutBuilderDelegate`](hkliveworkoutbuilderdelegate.md) — A protocol that defines methods for receiving updates from a live workout builder.
- [`HKLiveWorkoutDataSource`](hkliveworkoutdatasource.md) — A data source that automatically provides live data from an active workout session.

### Activity rings

- [`HKActivitySummary`](hkactivitysummary.md) — An object that contains the move, exercise, and stand data for a given day.
- [`HKActivitySummaryQueryDescriptor`](hkactivitysummaryquerydescriptor.md) — A query interface that reads activity summaries using Swift concurrency.
- [`HKActivitySummaryQuery`](hkactivitysummaryquery.md) — A query for reading activity summary objects from the HealthKit store.
- [`HKActivityRingView`](../healthkitui/hkactivityringview.md) — A view that uses the Move, Exercise, and Stand activity rings to display data from a HealthKit activity summary object.
- [`HKActivityMoveModeObject`](hkactivitymovemodeobject.md) — An object that contains a movement mode value.

### Route data

- [Creating a workout route](creating-a-workout-route.md) — Record the user’s route during a workout.
- [Reading route data](reading-route-data.md) — Access the user’s route for a workout.
- [`HKWorkoutRouteBuilder`](hkworkoutroutebuilder.md) — A builder object that incrementally constructs a workout route.
- [`HKWorkoutRoute`](hkworkoutroute.md) — A sample that contains a workout’s route data.
- [`HKWorkoutRouteQueryDescriptor`](hkworkoutroutequerydescriptor.md) — A query interface that reads the location data stored in a workout route using Swift concurrency.
- [`HKWorkoutRouteQuery`](hkworkoutroutequery.md) — A query to access the location data stored in a workout route.
- [`HKWorkoutRouteTypeIdentifier`](hkworkoutroutetypeidentifier.md) — A series sample containing location data that defines the route the user took during a workout.
- [`HKSeriesBuilder`](hkseriesbuilder.md) — An abstract base class for building series samples.
- [`HKSeriesSample`](hkseriessample.md) — An abstract base class that defines samples that contain a series of items.

### Workout zones

- [Tracking heart rate zones for workouts](tracking-heart-rate-zones-for-workouts.md) — Start a workout on iOS or watchOS and track and display heart rate zones.
- [Accessing workout zone data](accessing-workout-zone-data.md) — Provide training insights to people on your app using workout zone data.
- [`HKWorkoutZone`](hkworkoutzone.md) — A structure that represents a single zone with defined thresholds for a quantity type.
- [`HKWorkoutZoneConfiguration`](hkworkoutzoneconfiguration.md) — A structure that defines a complete set of zones for a quantity type.
- [`HKWorkoutZoneDuration`](hkworkoutzoneduration.md) — A structure that represents the time spent in a specific zone during a workout or activity.
- [`HKWorkoutZoneGroup`](hkworkoutzonegroup.md) — A structure that contains zone configuration and time-in-zone data for a quantity type.
- [`HKLiveWorkoutZoneUpdate`](hkliveworkoutzoneupdate.md) — A structure that contains information about zone transitions during a live workout session.
