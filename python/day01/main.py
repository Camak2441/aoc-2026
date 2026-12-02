from functools import *
import sys

with open("input.txt", "r") as fp:
    print(reduce(lambda v1, v2: v1 * v2[1], sorted([(v, k) for k, v in reduce(lambda d1, d2: {k: d1.get(k, 0) + d2.get(k, 0) for k in set([*d1.keys(), *d2.keys()])}, map(lambda x: {int(x): 1}, fp.read().split("\n")[:-1]), {}).items()], reverse = sys.argv[1] != "1")[:3], 1))