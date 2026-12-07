from functools import *
import sys
import numpy as np

point_set = set()

def parse_line(line):
    if "between" in line:
        parts = line.split(" is between ")
        end_points = parts[1].split(" and ")
        point_set.add(parts[0])
        for end_point in end_points:
            point_set.add(end_point)
        return ("Between", parts[0], *end_points)
    if "at" in line:
        parts = line.split(" is at ")
        point_set.add(parts[0])
        return ("At", parts[0], *(int(x) for x in parts[1].split(",")))
    if "from" in line:
        parts = line.split(" from ")
        sub_parts = parts[0].split(" is ")
        point_set.add(sub_parts[0])
        point_set.add(parts[1])
        return ("From", sub_parts[0], *(int(x) for x in sub_parts[1].split(",")), parts[1])
    raise Exception()

constraints = []

with open("input.txt", "r") as fp:
    for line in fp.read().split("\n"):
        constraints.append(parse_line(line))

point_set = [*point_set]

a = np.zeros((len(constraints), len(point_set)))
ys = np.zeros((len(constraints), 2))

for i in range(len(constraints)):
    constraint = constraints[i]
    #print(constraint)
    match constraint[0]:
        case "Between":
            _, mid, start, end = constraint
            a[i][point_set.index(mid)] = 2
            a[i][point_set.index(start)] = -1
            a[i][point_set.index(end)] = -1
        case "At":
            _, point, x, y = constraint
            a[i][point_set.index(point)] = 1
            ys[i][0] = x
            ys[i][1] = y
        case "From":
            _, point, x, y, start = constraint
            a[i][point_set.index(point)] = 1
            a[i][point_set.index(start)] = -1
            ys[i][0] = x
            ys[i][1] = y

ata = np.matmul(np.transpose(a), a)
iata = np.linalg.pinv(ata)

xs = np.matmul(iata, np.matmul(np.transpose(a), ys))

print(str(int(xs[point_set.index("X")][0] + 0.5)) + "," + str(int(xs[point_set.index("X")][1] + 0.5)))