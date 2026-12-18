.pragma library

var HALF_LIFE_MS = 14 * 24 * 3600 * 1000
var MAX_ENTRIES = 500

function _entry(v, now) {
    if (typeof v === "number") return { c: v, t: now }
    if (v && typeof v.c === "number" && typeof v.t === "number") return v
    return { c: 0, t: now }
}

function score(map, key, now) {
    if (!map || map[key] === undefined) return 0
    var e = _entry(map[key], now)
    return e.c * Math.pow(0.5, Math.max(0, now - e.t) / HALF_LIFE_MS)
}

function bump(map, key, now) {
    var out = {}
    for (var k in map) out[k] = map[k]
    out[key] = { c: score(map, key, now) + 1, t: now }
    return prune(out, now)
}

function prune(map, now) {
    var keys = Object.keys(map)
    if (keys.length <= MAX_ENTRIES) return map
    keys.sort(function(a, b) { return score(map, b, now) - score(map, a, now) })
    var out = {}
    for (var i = 0; i < MAX_ENTRIES; i++) out[keys[i]] = map[keys[i]]
    return out
}

function rank(items, keyFn, map, now) {
    var tagged = items.map(function(item, i) { return { item: item, i: i, s: score(map, keyFn(item), now) } })
    tagged.sort(function(a, b) { return a.s !== b.s ? b.s - a.s : a.i - b.i })
    return tagged.map(function(x) { return x.item })
}

function usageKey(data) {
    if (!data) return ""
    if (data.isWallpaper || data.isCalc || data.isCalcError || data.isWeb) return ""
    if (data.path) return "f:" + data.path
    if (data.title && !data.name) return "s:" + data.title
    return data.name || data.title || ""
}
