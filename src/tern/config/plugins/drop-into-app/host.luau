-- Types a dropped path into the app as Tern's own center drop does:
-- relative to the pane's cwd, ~-abbreviated outside it, shell-quoted, then a
-- space.

local function shell_quote(text: string): string
	local home, rest = "", text
	if text:sub(1, 2) == "~/" then
		home, rest = "~/", text:sub(3)
	end
	if rest ~= "" and not rest:match("[^%w@%%%+%=:,./_%-]") then
		return home .. rest
	end
	return home .. "'" .. string.gsub(rest, "'", "'\\''") .. "'"
end

local function path_text(cwd: string, path: string): string
	local text = nil
	if cwd ~= "" then
		if path == cwd then
			text = "."
		elseif cwd == "/" then
			if path:sub(1, 1) == "/" and #path > 1 then
				text = path:sub(2)
			end
		elseif path:sub(1, #cwd + 1) == cwd .. "/" then
			text = path:sub(#cwd + 2)
		end
	end
	if text == nil then
		local home = tern.getenv("HOME") or ""
		if home ~= "" and path == home then
			text = "~"
		elseif home ~= "" and path:sub(1, #home + 1) == home .. "/" then
			text = "~/" .. path:sub(#home + 2)
		else
			text = path
		end
	end
	return shell_quote(text)
end

tern.on("message", function(ev)
	if ev.data.op ~= "insert" then
		return nil
	end
	tern.pane.write(ev.data.pane, path_text(ev.data.cwd or "", ev.data.path) .. " ")
	return { ok = true }
end)
