import sys,unittest
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from compare_xml import compare
from validate_xml import CONTRACTS
BASE=''.join(f'<rect name="{n}"><x>10</x><width>100</width><string>&sLabel;</string><id>5</id></rect>' for n in CONTRACTS['inventory'])
class Compare(unittest.TestCase):
    def test_geometry(self):
        r=compare('inventory',BASE,BASE.replace('<x>10</x>','<x>20</x>')); self.assertEqual(r['status'],'geometry-only'); self.assertEqual(len(r['changes']),4)
    def test_id(self): self.assertEqual(compare('inventory',BASE,BASE.replace('<id>5','<id>6'))['status'],'blocked')
    def test_entity(self): self.assertEqual(compare('inventory',BASE,BASE.replace('&sLabel;','&sOther;'))['status'],'blocked')
    def test_expression(self): self.assertEqual(compare('inventory',BASE,BASE.replace('<x>10</x>','<x><copy src="parent" trait="x"/></x>'))['status'],'blocked')
    def test_missing(self): self.assertEqual(compare('inventory',BASE,BASE.replace('TabButtonTemplate','Removed'))['status'],'blocked')
    def test_order(self): self.assertEqual(compare('inventory',BASE,BASE.replace('IM_InventoryListTemplateRect','TEMP').replace('IM_InventoryListTemplate"','IM_InventoryListTemplateRect"').replace('TEMP','IM_InventoryListTemplate'))['status'],'blocked')
if __name__=='__main__': unittest.main()
