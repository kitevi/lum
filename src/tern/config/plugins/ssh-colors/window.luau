-- Tern 1.0.2 accepts OSC 11 (set background) but doesn't paint it, so the
-- colors ssh() in ~/.bashrc sets never show. This tints each pane from the
-- command it is running instead.

local COLORS = {
	{ prefix = "PROD", color = "#F0D0D0" },
	{ prefix = "TEST", color = "#D0F0D0" },
}

-- The command line running in each pane.
local lines: { [number]: string } = {}
local applied = ""

local function color_for(line: string?): string?
	if line == nil then
		return nil
	end
	for _, rule in COLORS do
		if string.find(line, "%f[%w]ssh%s.*%f[%w]" .. rule.prefix .. "%-") then
			return rule.color
		end
	end
	return nil
end

-- CSS can't tell panes apart by id. The focused one has the class `on`; the
-- others are found by their title, which Tern keeps on each pane's header.
local function selector(title: string, focused: boolean): string
	if focused then
		return ".tn-pane.on"
	end
	local text = string.gsub(title, '[\\"%c]', function(c)
		return string.format("\\%x ", string.byte(c))
	end)
	return '.tn-pane:not(.on):has(> .tn-head[title="' .. text .. '"])'
end

local function apply(cx)
	local css = ""
	local focused = cx.session:focused()
	for _, pane in cx.session:panes() do
		local color = color_for(lines[pane.pane])
		if color ~= nil then
			local at = selector(pane.title, pane.pane == focused)
			css ..= string.format(
				"%s { --tv-bg: %s; --bg-3: %s; background-color: %s; }\n%s > .tn-body, %s > .tn-body > .tv { background-color: %s; }\n",
				at, color, color, color, at, at, color
			)
		end
	end
	if css ~= applied then
		applied = css
		tern.css("tint", css)
	end
end

-- Read what every pane runs now, so sessions opened before a reload count.
local function sync(cx)
	local now = {}
	for _, pane in cx.session:panes() do
		if pane.running ~= nil then
			now[pane.pane] = pane.running.line
		end
	end
	lines = now
	apply(cx)
end

tern.on("window_start", sync)
tern.on("focus", function(_ev, cx)
	sync(cx)
end)
tern.on("command_started", function(ev, cx)
	lines[ev.pane] = ev.line
	apply(cx)
end)
tern.on("command_finished", function(ev, cx)
	lines[ev.pane] = nil
	apply(cx)
end)
tern.on("pane_closed", function(_ev, cx)
	sync(cx)
end)
tern.on("title", function(_ev, cx)
	sync(cx)
end)
