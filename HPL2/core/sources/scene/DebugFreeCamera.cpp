#include "scene/DebugFreeCamera.h"

#include "input/Input.h"
#include "input/Keyboard.h"
#include "input/Mouse.h"

namespace hpl {

	void cDebugFreeCamera::Update(float afTimeStep)
	{
		if(mpCamera == NULL || mpInput == NULL) return;

		iMouse *pMouse = mpInput->GetMouse();
		bool bLook = pMouse && pMouse->ButtonIsDown(eMouseButton_Right);
		cVector2l vMousePos = bLook ? pMouse->GetAbsPosition() : cVector2l(0, 0);

		iKeyboard *pKeyboard = mpInput->GetKeyboard();
		unsigned int lKeys = 0;
		if(pKeyboard)
		{
			const eKey vKeys[] = {eKey_W, eKey_S, eKey_D, eKey_A, eKey_E, eKey_Q};
			if(pKeyboard->KeyIsDown(eKey_LeftShift) || pKeyboard->KeyIsDown(eKey_RightShift)) lKeys |= 1;
			for(int i = 0; i < 6; ++i)
				if(pKeyboard->KeyIsDown(vKeys[i])) lKeys |= 2u << i;
		}

		ohpl_debug_free_camera_update(&mState, mpCamera, bLook, vMousePos.x, vMousePos.y, pKeyboard != NULL, lKeys, afTimeStep);
	}

}
