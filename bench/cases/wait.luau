local task = require("@lune/task")

local total = 0
for _ = 1, 200 do
	total += task.wait()
end
print(total > 0)
