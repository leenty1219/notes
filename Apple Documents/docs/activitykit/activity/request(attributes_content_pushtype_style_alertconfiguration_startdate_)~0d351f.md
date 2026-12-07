---
title: "request(attributes:content:pushType:style:alertConfiguration:startDate:)"
path: /documentation/activitykit/activity/request(attributes:content:pushtype:style:alertconfiguration:startdate:)
url: https://developer.apple.com/documentation/activitykit/activity/request(attributes:content:pushtype:style:alertconfiguration:startdate:)
kind: method
module: ActivityKit
platforms: "iOS 26.0+ (deprecated 26.0), iPadOS 26.0+ (deprecated 26.0)"
---

# request(attributes:content:pushType:style:alertConfiguration:startDate:)

*Type Method*

**Availability:** iOS 26.0+ (deprecated 26.0), iPadOS 26.0+ (deprecated 26.0)

```swift
static func request(attributes: Attributes, content: ActivityContent<Activity<Attributes>.ContentState>, pushType: PushType? = nil, style: ActivityStyle, alertConfiguration: AlertConfiguration, startDate: Date) throws -> Activity<Attributes>
```

## Mentioned in

- [Displaying live data with Live Activities](../displaying-live-data-with-live-activities.md)

## See Also

### Starting a Live Activity

- [`request(attributes:content:pushType:)`](request(attributes_content_pushtype_)~f7f3e2.md) — Requests and starts a standard Live Activity.
- [`request(attributes:content:pushType:style:)`](request(attributes_content_pushtype_style_)~22d12d.md) — Requests and starts a Live Activity.
- [`request(attributes:content:pushType:style:alertConfiguration:start:)`](request(attributes_content_pushtype_style_alertconfiguration_start_)~18f884.md) — Requests and schedules a Live Activity for a specific date.
- [`attributes`](attributes.md) — A set of attributes that describe a Live Activity and its content.
- [`ActivityAttributes`](../activityattributes.md) — The protocol you implement to describe the content of a Live Activity.
- [`ActivityStyle`](../activitystyle.md)
- [`content`](content.md) — The dynamic content of a Live Activity.
- [`ActivityContent`](../activitycontent.md) — A structure that describes the state and configuration of a Live Activity.
- [`Activity.ContentState`](contentstate-swift.typealias.md) — The type alias for the structure that describes the dynamic content of a Live Activity.
- [`PushType`](../pushtype.md) — The structure that offers constants you use to configure a Live Activity to receive updates through ActivityKit push notifications.
- [`ActivityAuthorizationError`](../activityauthorizationerror.md) — An error that indicates why the request to start a Live Activity failed.
