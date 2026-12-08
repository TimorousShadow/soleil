local task = require("@lune/task")

local done = 0
for _ = 1, 100000 do
	task.spawn(function()
		done += 1
	end)
end
for _ = 1, 100000 do
	task.defer(function()
		done += 1
	end)
end
local waiting = 0
for _ = 1, 2000 do
	task.spawn(function()
		task.wait()
		waiting += 1
	end)
end
while waiting < 2000 do
	task.wait()
end
print(done + waiting)
