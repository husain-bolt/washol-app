import Foundation

struct Prayer: Identifiable {
    let name: String
    let icon: String
    let date: Date
    let calendar: Calendar
    var id: Date { date }
    var time: String {
        let c = calendar.dateComponents([.hour,.minute], from: date)
        return String(format:"%02d:%02d", c.hour!, c.minute!)
    }
    func remaining(_ now: Date) -> String {
        let seconds = max(0, Int(ceil(date.timeIntervalSince(now))))
        return String(format:"%02d:%02d:%02d", seconds/3600, seconds/60%60, seconds%60)
    }
}

struct Schedule {
    let latitude, longitude: Double
    var calendar: Calendar = .current

    // Solar coordinates at approximate local solar noon, angles in radians.
    func day(_ date: Date) -> [Prayer] {
        let rad = Double.pi / 180
        let midnight = calendar.startOfDay(for: date)
        let localNoon = calendar.date(bySettingHour: 12, minute: 0, second: 0, of: midnight)!
        let offset = Double(calendar.timeZone.secondsFromGMT(for: localNoon))
        let correction = (offset - longitude * 240 + 43200).truncatingRemainder(dividingBy: 86400)
        let meanNoon = localNoon.addingTimeInterval((correction + 86400).truncatingRemainder(dividingBy:86400) - 43200)
        let days = meanNoon.timeIntervalSince1970 / 86400 - 10957.5
        let anomaly = (357.529 + 0.98560028 * days) * rad
        let mean = (280.459 + 0.98564736 * days) * rad
        let ecliptic = mean + rad * (1.915*sin(anomaly) + 0.020*sin(2*anomaly))
        let tilt = (23.439 - 0.00000036 * days) * rad
        let dec = asin(sin(tilt)*sin(ecliptic))
        let diff = mean - atan2(cos(tilt)*sin(ecliptic),cos(ecliptic))
        let noon = meanNoon.timeIntervalSince1970 - atan2(sin(diff),cos(diff)) / rad * 240
        let lat = latitude * rad
        func angle(_ altitude: Double) -> Double {
            acos((sin(altitude)-sin(lat)*sin(dec))/(cos(lat)*cos(dec))) / rad * 240
        }
        let asar = atan(1/(1+tan(abs(lat-dec))))
        let offsets = [-angle(-20*rad),0,angle(asar),angle(-rad),angle(-18*rad)]
        guard offsets.allSatisfy({ $0.isFinite }), offsets == offsets.sorted() else { return [] }
        let names = ["Subuh","Zuhur","Asar","Magrib","Isya"]
        let icons = ["sunrise.fill","sun.max.fill","sun.haze.fill","sunset.fill","moon.stars.fill"]
        return offsets.indices.map { i in
            let minutes = ceil((noon + offsets[i])/60) + 2
            return Prayer(name:names[i],icon:icons[i],date:Date(timeIntervalSince1970:minutes*60),calendar:calendar)
        }
    }
}

func placeLabel(city: String?, district: String?, region: String?, country: String?) -> String? {
    let parts = [city, district, region, country].map { $0?.trimmingCharacters(in: .whitespacesAndNewlines) ?? "" }
    guard let place = parts.first(where: { !$0.isEmpty }) else { return nil }
    let nation = parts[3]
    return nation.isEmpty || place.caseInsensitiveCompare(nation) == .orderedSame ? place : place + ", " + nation
}
