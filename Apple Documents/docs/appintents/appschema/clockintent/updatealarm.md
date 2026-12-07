---
title: "updateAlarm"
path: /documentation/appintents/appschema/clockintent/updatealarm
url: https://developer.apple.com/documentation/appintents/appschema/clockintent/updatealarm
kind: property
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# updateAlarm

*Instance Property*

An intent schema that updates the alarm, for example, turn on / off the alarm, change the label, time, or repeating schedule.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
var updateAlarm: some AppSchemaIntent { get }
```

## Discussion

To make your app’s actions available to Apple Intelligence, conform your [`AppIntent`](../../appintent.md) to a schema that describes your action to the system. If your app’s functionality aligns with the `clock` domain and one of your app’s actions matches the `updateAlarm` schema, you can generate the properties and protocol conformance the schema requires for your intent implementation with the `@AppIntent( .clock.updateAlarm)` Swift macro. To make your app work with Siri, see [Apple Intelligence and Siri AI](../../apple-intelligence-and-siri-ai.md).

The following example shows an intent that conforms to the `updateAlarm` schema:

```swift
@AppIntent(schema: .clock.updateAlarm)
struct UpdateAlarmIntent {
    var alarm: <#AlarmEntity#>
    var isEnabled: Bool?
    var time: DateComponents?
    var label: String?
    var recurrenceDays: Calendar.RecurrenceRule?
    var allowsSnooze: Bool?

    func perform() async throws -> some ReturnsValue<<#AlarmEntity#>> {
        <#code#>
    }
}
```

The schema supports the following system experiences:

- Siri
- Shortcuts

For more information about the App Intents framework and the experiences it supports, see [Getting started with the App Intents framework](../../getting-started-with-the-app-intents-framework.md).

## See Also

### Actions

- [`cancelTimer`](canceltimer.md) — An intent schema that cancels timers.
- [`createAlarm`](createalarm.md) — An intent schema that creates an alarm.
- [`createTimer`](createtimer.md) — An intent schema that creates a timer.
- [`deleteAlarm`](deletealarm.md) — An intent schema that deletes the alarms.
- [`dismissAlarm`](dismissalarm.md) — An intent schema that dismisses a firing or snoozed alarm.
- [`pauseTimer`](pausetimer.md) — An intent schema that pauses a timer.
- [`resumeTimer`](resumetimer.md) — An intent schema that resumes a timer.
- [`snoozeAlarm`](snoozealarm.md) — An intent schema that snoozes the firing alarm.
- [`updateTimer`](updatetimer.md) — An intent schema that updates the timer’s attributes.
- [`AppSchema.ClockIntent`](../clockintent.md) — Identifies intent schemas in the clock domain.
