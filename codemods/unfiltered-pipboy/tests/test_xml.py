import sys
import unittest
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from validate_xml import check,CONTRACTS
class Contracts(unittest.TestCase):
    def test_present(self):
        for kind,names in CONTRACTS.items():
            xml=''.join(f'<rect name="{n.lower()}"><string>&sLabel;</string></rect>' for n in names)
            self.assertEqual(check(kind,xml)['status'],'subset-present')
    def test_missing(self):
        for kind,names in CONTRACTS.items():
            r=check(kind,''.join(f'<rect name="{n}"/>' for n in names[1:]))
            self.assertEqual(r,{'status':'missing','missing':[names[0]]})
    def test_invalid(self):
        for text in ['<rect>','<include src="x.xml"/>','<!DOCTYPE x [<!ENTITY z SYSTEM "file:///x">]>']:
            self.assertEqual(check('map',text)['status'],'unresolved')
    def test_no_false_text_match(self):
        self.assertEqual(check('inventory','<rect><string>IM_InventoryListTemplate</string></rect>')['status'],'missing')
if __name__=='__main__': unittest.main()
