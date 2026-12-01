#ifndef HPL_DEBUG_FREE_CAMERA_H
#define HPL_DEBUG_FREE_CAMERA_H

#include "engine/Updateable.h"

struct OhplFreeCamera
{
	bool first_update;
	int last_mouse_x;
	int last_mouse_y;
};

extern "C" void ohpl_debug_free_camera_update(OhplFreeCamera *state, void *camera, bool look, int mouse_x, int mouse_y,
											  bool has_keyboard, unsigned int keys, float time_step);

namespace hpl {

	class cCamera;
	class cInput;

	class cDebugFreeCamera : public iUpdateable
	{
	public:
		cDebugFreeCamera(cCamera *apCamera, cInput *apInput) : iUpdateable("DebugFreeCamera"), mpCamera(apCamera), mpInput(apInput) {}

		void Update(float afTimeStep);

	private:
		cCamera *mpCamera;
		cInput *mpInput;
		OhplFreeCamera mState = {true, 0, 0};
	};

}

#endif
