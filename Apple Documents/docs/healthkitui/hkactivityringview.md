---
title: "HKActivityRingView"
path: /documentation/healthkitui/hkactivityringview
url: https://developer.apple.com/documentation/healthkitui/hkactivityringview
kind: class
module: HealthKitUI
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.0+, visionOS 1.0+"
---

# HKActivityRingView

*Class*

A view that uses the Move, Exercise, and Stand activity rings to display data from a HealthKit activity summary object.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.0+, visionOS 1.0+

```swift
class HKActivityRingView
```

## Mentioned in

- [Executing Activity Summary Queries](../healthkit/executing-activity-summary-queries.md)

## Overview

Use [`HKActivityRingView`](hkactivityringview.md) to display data from an [`HKActivitySummary`](../healthkit/hkactivitysummary.md) object. For example, the following image shows how the rings can display a summary view of a person’s activity.

![Two partially filled and one completely filled colored concentric rings on a black background.](https://developer.apple.com/images/com.apple.healthkit/media-1965751@2x.png)

To display activity summary data from the HealthKit store, use an [`HKActivitySummaryQuery`](../healthkit/hkactivitysummaryquery.md) object. You can also instantiate and display your own [`HKActivitySummary`](../healthkit/hkactivitysummary.md) objects, as needed.

The activity ring view always appears as a black rectangle with colored concentric rings. The rings are centered in the view and are sized to fit the available space.

![Two partially filled and one completely filled colored concentric rings centered on a black rectangle background.](https://developer.apple.com/images/com.apple.healthkit/media-1965753@2x.png)

The activity ring view displays different rings depending on the properties defined in the ring view’s [`HKActivitySummary`](../healthkit/hkactivitysummary.md) property. When the view’s [`HKActivitySummary`](../healthkit/hkactivitysummary.md) has [`activityMoveMode`](../healthkit/hkactivitymovemodeobject/activitymovemode.md) set to [`appleMoveTime`](../healthkit/hkactivitysummary/applemovetime.md) and `nil` values for [`appleExerciseTimeGoal`](../healthkit/hkactivitysummary/appleexercisetimegoal.md) and [`appleStandHoursGoal`](../healthkit/hkactivitysummary/applestandhoursgoal.md) the ring only displays the red Move ring. Otherwise, it displays the Move, Exercise, and Stand activity as red, green, and blue concentric rings. Summary data from the HealthKit store only displays the Move ring when the person hasn’t paired an Apple Watch.

The rings can display as either empty or with a dot at the top of the ring to display a lack of data. Empty rings indicate that the activity summary is missing, and a dot at the top indicates that the activity summary’s values are set to zero.

If the ring has a `nil`-valued `activitySummary` quantity properties, the rings appear empty. Use this to indicate that there is no summary data available for the specified day. For example, dates in the future.

![Three dimly colored concentric rings.](https://developer.apple.com/images/com.apple.healthkit/media-2556410@2x.png)

If the summary has zero-valued quantities set for its value properties, the ring displays a dot at the top of the ring. Use this to indicate that the person hasn’t burned any active calories, exercised, or earned any stand hours for the specified day.

![Three dimly colored concentric rings with a bright dot at the top of each ring.](https://developer.apple.com/images/com.apple.healthkit/media-2556419@2x.png)

To display data for a ring, the [`HKActivitySummary`](../healthkit/hkactivitysummary.md) object must have a non-`nil` quantity for both the corresponding value property and the goal property.

| Ring | Value property | Goal property |
|---|---|---|
| Move | [`activeEnergyBurned`](../healthkit/hkactivitysummary/activeenergyburned.md) | [`activeEnergyBurnedGoal`](../healthkit/hkactivitysummary/activeenergyburnedgoal.md) |
| Exercise | [`appleExerciseTime`](../healthkit/hkactivitysummary/appleexercisetime.md) | [`appleExerciseTimeGoal`](../healthkit/hkactivitysummary/appleexercisetimegoal.md) |
| Stand | [`appleStandHours`](../healthkit/hkactivitysummary/applestandhours.md) | [`appleStandHoursGoal`](../healthkit/hkactivitysummary/applestandhoursgoal.md) |

Move only ring properties:

| Ring | Value property | Goal property |
|---|---|---|
| Move | [`appleMoveTime`](../healthkit/hkactivitysummary/applemovetime.md) \| [`activeEnergyBurned`](../healthkit/hkactivitysummary/activeenergyburned.md) | [`appleMoveTimeGoal`](../healthkit/hkactivitysummary/applemovetimegoal.md) \| [`activeEnergyBurnedGoal`](../healthkit/hkactivitysummary/activeenergyburnedgoal.md) |

The activity ring view colors a percentage of each ring based on these properties, as shown here:

```objc
ring percent = value property quantity / goal property quantity
```

![One partially filled colored concentric ring on a black background.](https://developer.apple.com/images/com.apple.healthkit/single-ring@2x.png)

The following code snippet shows how to manually display only the Move ring:

```swift
let moveOnlySummary = HKActivitySummary()
moveOnlySummary.activityMoveMode = .appleMoveTime
moveOnlySummary.appleMoveTime = HKQuantity(unit: .minute(), doubleValue: 60.0)
moveOnlySummary.appleMoveTimeGoal = HKQuantity(unit: .minute(), doubleValue: 90.0)
```

## Topics

### Setting the activity summary

- [`activitySummary`](hkactivityringview/activitysummary.md) — The active summary displayed by the activity ring view.
- [`setActivitySummary(_:animated:)`](hkactivityringview/setactivitysummary(__animated_)~b76a1c.md) — Sets the activity summary displayed by the activity ring view.

## Relationships

### Inherits From

- [`UIView`](../uikit/uiview.md) — An object that manages the content for a rectangular area on the screen.

### Conforms To

- [`CALayerDelegate`](../quartzcore/calayerdelegate.md) — Methods your app can implement to respond to layer-related events.
- [`CLBodyIdentifiable`](../corelocation/clbodyidentifiable.md) — A type that identifies a physical body or view for heading calculations.
- [`CMBodyIdentifiable`](../coremotion/cmbodyidentifiable.md) — A type that identifies a physical body or view for device-motion calculations.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSTouchBarProvider`](../appkit/nstouchbarprovider.md) — A protocol that an object adopts to create a bar object in your app.
- [`UIAccessibilityIdentification`](../uikit/uiaccessibilityidentification.md) — Methods that associate a unique identifier with elements in your user interface.
- [`UIActivityItemsConfigurationProviding`](../uikit/uiactivityitemsconfigurationproviding.md) — An interface that provides a source for shareable content to fulfill user requests to share current content.
- [`UIAppearance`](../uikit/uiappearance.md) — A collection of methods that gives you access to the appearance proxy for a class.
- [`UIAppearanceContainer`](../uikit/uiappearancecontainer.md) — A protocol that a class must adopt to allow appearance customization using the [`UIAppearance`](../uikit/uiappearance.md) API.
- [`UICoordinateSpace`](../uikit/uicoordinatespace.md) — A set of methods for converting between different frames of reference on a screen.
- [`UIDynamicItem`](../uikit/uidynamicitem.md) — A set of methods that can make a custom object eligible to participate in UIKit Dynamics.
- [`UIFocusEnvironment`](../uikit/uifocusenvironment.md) — A set of methods that define the focus behavior for a branch of the view hierarchy.
- [`UIFocusItem`](../uikit/uifocusitem.md) — An object that can become focused.
- [`UIFocusItemContainer`](../uikit/uifocusitemcontainer.md) — The container responsible for providing geometric context to focus items within a given focus environment.
- [`UILargeContentViewerItem`](../uikit/uilargecontentvieweritem.md) — Methods that provide details about how to display your custom content in the large content viewer.
- [`UIPasteConfigurationSupporting`](../uikit/uipasteconfigurationsupporting.md) — The interface that determines whether a responder object supports paste configuration.
- [`UIPopoverPresentationControllerSourceItem`](../uikit/uipopoverpresentationcontrollersourceitem.md) — A type that can be an anchor for a popover presentation controller.
- [`UIResponderStandardEditActions`](../uikit/uiresponderstandardeditactions.md) — A set of standard methods that apps can adopt to support editing.
- [`UITraitChangeObservable`](../uikit/uitraitchangeobservable-67e94.md) — A type that calls your code in reaction to changes in the trait environment.
- [`UITraitEnvironment`](../uikit/uitraitenvironment.md) — A set of methods that makes the iOS interface environment available to your app.
- [`UIUserActivityRestoring`](../uikit/uiuseractivityrestoring.md) — The protocol you adopt to restore an object’s state from a user activity.
