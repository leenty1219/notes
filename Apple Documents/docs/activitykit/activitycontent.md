---
title: "ActivityContent"
path: /documentation/activitykit/activitycontent
url: https://developer.apple.com/documentation/activitykit/activitycontent
kind: struct
module: ActivityKit
platforms: "iOS 16.2+, iPadOS 16.2+"
---

# ActivityContent

*Structure*

A structure that describes the state and configuration of a Live Activity.

**Availability:** iOS 16.2+, iPadOS 16.2+

```swift
struct ActivityContent<State> where State : Decodable, State : Encodable, State : Hashable
```

## Mentioned in

- [Displaying live data with Live Activities](displaying-live-data-with-live-activities.md)

## Topics

### Describing a Live Activity

- [`init(state:staleDate:relevanceScore:)`](activitycontent/init(state_staledate_relevancescore_)~b7dc17.md) — Creates the object that describes the state and configuration of a Live Activity.
- [`state`](activitycontent/state.md) — The current state of a Live Activity in its life cycle.
- [`staleDate`](activitycontent/staledate.md) — The date when the system considers the Live Activity to be out of date.
- [`relevanceScore`](activitycontent/relevancescore.md) — A score you assign that determines the order in which your Live Activities appear when you start several Live Activities for your app.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Starting a Live Activity

- [`request(attributes:content:pushType:)`](activity/request(attributes_content_pushtype_)~f7f3e2.md) — Requests and starts a standard Live Activity.
- [`request(attributes:content:pushType:style:)`](activity/request(attributes_content_pushtype_style_)~22d12d.md) — Requests and starts a Live Activity.
- [`request(attributes:content:pushType:style:alertConfiguration:start:)`](activity/request(attributes_content_pushtype_style_alertconfiguration_start_)~18f884.md) — Requests and schedules a Live Activity for a specific date.
- [`request(attributes:content:pushType:style:alertConfiguration:startDate:)`](activity/request(attributes_content_pushtype_style_alertconfiguration_startdate_)~0d351f.md) *(deprecated)*
- [`attributes`](activity/attributes.md) — A set of attributes that describe a Live Activity and its content.
- [`ActivityAttributes`](activityattributes.md) — The protocol you implement to describe the content of a Live Activity.
- [`ActivityStyle`](activitystyle.md)
- [`content`](activity/content.md) — The dynamic content of a Live Activity.
- [`Activity.ContentState`](activity/contentstate-swift.typealias.md) — The type alias for the structure that describes the dynamic content of a Live Activity.
- [`PushType`](pushtype.md) — The structure that offers constants you use to configure a Live Activity to receive updates through ActivityKit push notifications.
- [`ActivityAuthorizationError`](activityauthorizationerror.md) — An error that indicates why the request to start a Live Activity failed.
