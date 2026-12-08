local fs = require("@lune/fs")
local process = require("@lune/process")

local dir = (process.env.TEMP or process.env.TMPDIR or "/tmp") .. "/soleil-bench-fs"
if fs.isDir(dir) then
	fs.removeDir(dir)
end
fs.writeDir(dir)
local body = string.rep("line of text\n", 200)
for i = 1, 2000 do
	fs.writeFile(`{dir}/{i}.txt`, body)
end
local total = 0
for _, name in fs.readDir(dir) do
	total += #fs.readFile(`{dir}/{name}`)
end
fs.removeDir(dir)
print(total)
