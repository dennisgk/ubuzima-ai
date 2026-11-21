import tempfile,pathlib,unittest
import cache_budget
class CacheBudgetTests(unittest.TestCase):
 def test_combined_budget_preserves_existing_files(self):
  with tempfile.TemporaryDirectory() as temporary:
   previous_root,previous_max=cache_budget.ROOT,cache_budget.MAX_BYTES
   try:
    cache_budget.ROOT=pathlib.Path(temporary);cache_budget.MAX_BYTES=5000
    folder=cache_budget.ROOT/'model-cache';folder.mkdir();original=folder/'existing-checkpoint';original.write_bytes(b'x'*4000)
    self.assertEqual(cache_budget.ensure_capacity(1000),4000)
    with self.assertRaises(RuntimeError):cache_budget.ensure_capacity(1001)
    self.assertEqual(original.stat().st_size,4000)
   finally:cache_budget.ROOT,cache_budget.MAX_BYTES=previous_root,previous_max
if __name__=='__main__':unittest.main()
