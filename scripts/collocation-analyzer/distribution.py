import json
import numpy as np
import matplotlib.pyplot as plt

INPUT_FILE = "../../data/generated/oanc_collocations.json"

with open(INPUT_FILE, encoding="utf-8") as f:
    data = json.load(f)

values = []

for lemma, pos_entries in data["entries"].items():
    for pos, entry in pos_entries.items():
        for relation, collocations in entry.items():
            if relation == "freq":
                continue

            for collocation in collocations:
                values.append(float(collocation[2]))

values = np.array(values)

if len(values) == 0:
    raise ValueError("No logDice values found")

print(f"Count:  {len(values):,}")
print(f"Min:    {values.min():.4f}")
print(f"Max:    {values.max():.4f}")
print(f"Mean:   {values.mean():.4f}")
print(f"Median: {np.median(values):.4f}")
print(f"Std:    {values.std():.4f}")

print("\nPercentiles:")
for p in [0, 1, 5, 10, 25, 50, 75, 90, 95, 99, 100]:
    print(f"{p:3d}%: {np.percentile(values, p):.4f}")

plt.figure(figsize=(10, 5))
plt.hist(values, bins=50)
plt.xlabel("logDice")
plt.ylabel("Count")
plt.title("Distribution of Collocation logDice")
plt.grid(axis="y", alpha=0.3)
plt.tight_layout()
plt.show()
