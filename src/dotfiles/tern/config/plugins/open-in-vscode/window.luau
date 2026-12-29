-- Tern opens file links in its own editor. Ctrl-clicked links in terminal
-- output, agent chats, Markdown and file blocks go through route.open with
-- origin "link"; open those in VS Code at the linked line instead. Files
-- opened from the Files pane, the palette or `tern open` keep Tern's editor,
-- and so do files on remote hosts, where VS Code is not this machine's.

local function is_local(req, cx)
	for _, host in cx.hosts:list() do
		if host.kind == "local" and host.name == req.host then
			return true
		end
	end
	return false
end

local function argv_for(req)
	if req.line == nil then
		return { "code", req.path }
	end
	local target = req.path .. ":" .. tostring(req.line)
	if req.col ~= nil then
		target ..= ":" .. tostring(req.col)
	end
	return { "code", "--goto", target }
end

tern.route.open(function(req, cx)
	if req.origin ~= "link" or not is_local(req, cx) then
		return nil
	end

	local ok, err = pcall(function()
		tern.process.spawn(argv_for(req))
	end)
	if not ok then
		cx:toast("error", "Open in VS Code failed", tostring(err))
		return nil
	end
	return { handled = true }
end)
